"""K-508. Aynı etiket çalışmasında süre, artefakt kimliği ve sahip kararlarını doğrula."""
from datetime import datetime, timedelta, timezone
from pathlib import Path
import re
import runpy

KORUMA = runpy.run_path(str(Path(__file__).with_name("yayin-koruma.py")))
DEPO_ID = int(KORUMA["DEPO_ID"])
ORTAM = KORUMA["ORTAM"]
SAYI = r"[1-9][0-9]*"
OZET = r"[0-9a-f]{64}"
URETIM_SINIRI = 5


def iste(kosul, hata):
    if not kosul:
        raise ValueError(hata)


def simdi():
    return datetime.now(timezone.utc)


def utc(deger):
    iste(re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z", deger), "UTC saniye gerekli")
    return datetime.fromisoformat(deger)


def artefakt(api, bag, run, ad):
    # Tek sayfaya sığmayan veya aynı ada birden çok karşılık veren kayıt belirsizdir.
    iste(re.fullmatch(SAYI, run), "çalışma kimliği")
    veri = api(f"/actions/runs/{run}/artifacts?per_page=100")
    liste = veri["artifacts"]
    iste(type(liste) is list and type(veri["total_count"]) is int and veri["total_count"] == len(liste)
         and len(liste) <= 100, "eksik artefakt listesi")
    es = [a for a in liste if a["name"].casefold() == ad.casefold()]
    iste(len(es) == 1 and es[0]["name"] == ad, "tek özgün artefakt gerekli")
    a = es[0]
    kaynak = a["workflow_run"]
    iste(type(a["id"]) is int and a["id"] > 0 and type(a["size_in_bytes"]) is int and a["size_in_bytes"] > 0
         and type(kaynak["id"]) is int and str(kaynak["id"]) == run
         and kaynak["repository_id"] == kaynak["head_repository_id"] == DEPO_ID
         and kaynak["head_sha"] == bag["sha"] and kaynak["head_branch"] == bag["etiket"]
         and re.fullmatch("sha256:" + OZET, a["digest"]), "artefakt kökeni veya özeti")
    bas, son = utc(a["created_at"]), utc(a["expires_at"])
    iste(a["expired"] is False and bas <= simdi() < son <= bas + timedelta(days=90),
         "artefaktın ömrü doldu veya saklama sınırı aşıldı")
    return dict(id=a["id"], ad=ad, run_id=int(run), sha256=a["digest"][7:], boyut=a["size_in_bytes"],
                olusturma=a["created_at"], bitis=a["expires_at"])


def deneme_isleri(api, run, deneme):
    sonuc = api(f"/actions/runs/{run}/attempts/{deneme}/jobs?per_page=100")
    isler = sonuc["jobs"]
    iste(type(isler) is list and type(sonuc["total_count"]) is int
         and sonuc["total_count"] == len(isler) <= 100, "eksik deneme kaydı")
    return isler


def uretim_denemesi(api, bag):
    """K-519. Üretim yalnız makine verilmediği veya iş iptal edildiği için, paketlemeden önce yinelenebilir."""
    run, sira = bag["run_id"], bag["run_attempt"]
    iste(re.fullmatch(SAYI, run) and re.fullmatch(SAYI, sira) and int(sira) <= URETIM_SINIRI, "üretim denemesi")
    for no in range(1, int(sira)):
        isler = deneme_isleri(api, run, no)
        iste(all(type(j["run_id"]) is int and str(j["run_id"]) == run and j["status"] == "completed"
                 and j["head_sha"] == bag["sha"] and j["head_branch"] == bag["etiket"]
                 and j["conclusion"] in ("success", "cancelled", "skipped") for j in isler)
             and any(j["conclusion"] == "cancelled" for j in isler),
             "başarısız üretim yinelenemez; yalnız iptal edilen iş yinelenir")
        # Paketleme bir kez başladıysa ikinci küme üretilemez.
        for ad in ("paketle", "yayinla"):
            secilen = [j for j in isler if j["name"] == ad]
            iste(len(secilen) == 1 and secilen[0]["conclusion"] == "skipped", "paketleme başladı; üretim yinelenemez")
    return int(sira)


def kabul_artefakti(api, bag):
    sira = uretim_denemesi(api, bag)
    run = bag["run_id"]
    kayit = artefakt(api, bag, run, f"kabul-{run}-{sira}")
    adlar = [a["name"].casefold() for a in api(f"/actions/runs/{run}/artifacts?per_page=100")["artifacts"]]
    iste(sum(ad.startswith("kabul-") for ad in adlar) == 1, "tek paket kümesi gerekli")
    return kayit


def deneme_denetle(api, run, deneme, sha, etiket, uretim=1):
    # Tam akışın yinelenmesi veya yalnızca başarılı bir işin yeniden çağrılması toparlama değildir.
    yol = f"/actions/runs/{run}/attempts/{deneme}"
    sonuc = api(yol + "/jobs?per_page=100")
    isler = sonuc["jobs"]
    iste(type(sonuc["total_count"]) is int and sonuc["total_count"] == len(isler)
         and len(isler) <= (100 if deneme == uretim else 1), "eksik veya farklı yayın denemesi")
    secilen = [j for j in isler if j["name"] == "yayinla"]
    iste(len(secilen) == 1 and type(secilen[0]["run_id"]) is int and secilen[0]["run_id"] == int(run)
         and type(secilen[0]["run_attempt"]) is int and secilen[0]["run_attempt"] == deneme
         and secilen[0]["status"] == "completed" and secilen[0]["head_sha"] == sha
         and secilen[0]["head_branch"] == etiket
         and secilen[0]["conclusion"] in ("failure", "cancelled", "timed_out"), "başarısız yayın işi gerekli")
    return utc(secilen[0]["completed_at"])


def etiket_yorumu(bag):
    return f"ETIKET {bag['run_id']} {bag['etiket']} {bag['sha']} {bag['rc_sha256']}"


def etiket_izni(api, bag):
    # Bu incelemede henüz nihai paket yok. İzin, bu kaynak ve RC zarfı ile sınırlıdır.
    run = bag["run_id"]
    iste(re.fullmatch(SAYI, run), "çalışma kimliği")
    ortam = api("/environments/zee-koruma")
    iste(ortam["name"] == "zee-koruma" and type(ortam["id"]) is int and ortam["id"] > 0
         and ortam["can_admins_bypass"] is False, "koruma ortamı")
    izinler = [a for a in api(f"/actions/runs/{run}/approvals")
               if any(e["id"] == ortam["id"] or e["name"] == "zee-koruma" for e in a["environments"])]
    iste(len(izinler) == 1 and len(izinler[0]["environments"]) == 1, "tek koruma izni")
    izin = izinler[0]
    e = izin["environments"][0]
    yorum = etiket_yorumu(bag)
    iste(e["id"] == ortam["id"] and e["name"] == "zee-koruma" and e["can_admins_bypass"] is False
         and izin["state"] == "approved" and KORUMA["sahip_mi"](izin["user"])
         and izin["comment"] == yorum, "etiket çalışma, kaynak ve RC izni")
    return dict(sahip_id=izin["user"]["id"], ortam_id=e["id"], yorum=yorum)


def kararlar(api, bag, kume_sha, env, islem_denetle):
    """REST geçmişinin sırasına veya belirtilmeyen bir onay zamanına güvenme."""
    run, sha, tag = bag["run_id"], bag["sha"], bag["etiket"]
    iste(re.fullmatch("[0-9a-f]{40}", sha) and re.fullmatch(OZET, kume_sha), "geçersiz küme özeti")
    sira = env["GITHUB_RUN_ATTEMPT"]
    iste(re.fullmatch(SAYI, sira) and re.fullmatch(SAYI, bag["run_attempt"])
         and islem_denetle(api, run, tag, sha) == sira, "üretim denemesi farklı")
    # Karar sırası, kümeyi üreten denemeden başlar.
    uretim = int(bag["run_attempt"])
    adet = int(sira) - uretim + 1
    iste(1 <= adet <= 50, "yayın denemesi")
    kabul = kabul_artefakti(api, bag)
    iste(str(kabul["id"]) == env["KABUL_ID"] and kabul["sha256"] == env["KABUL_SHA"],
         "üretim artefaktı farklı")
    ortam = api("/environments/" + ORTAM)
    iste(type(ortam["id"]) is int and ortam["id"] > 0 and ortam["name"] == ORTAM, "ortam kimliği")
    gecmis = api(f"/actions/runs/{run}/approvals")
    aday = [a for a in gecmis if any(e["id"] == ortam["id"] or e["name"] == ORTAM for e in a["environments"])]
    iste(len(aday) == adet, "her yayın denemesine ayrı sahip onayı gerekli")
    kararlar = {}
    p29 = None
    ek = None
    for a in aday:
        e = a["environments"][0]
        iste(len(a["environments"]) == 1 and e["id"] == ortam["id"] and e["name"] == ORTAM
             and e.get("can_admins_bypass") is False and a["state"] == "approved" and KORUMA["sahip_mi"](a["user"]), "sahip onayı")
        metin = a["comment"]
        sabit = f"{sha} {kume_sha} {kabul['id']} {kabul['sha256']}"
        es = re.fullmatch(rf"(YAYIN|TOPARLA) ({SAYI}) ([^ ]+) {sabit} (.+)", metin)
        iste(es, "sahip kararı kaynak ve aynı küme için olmalı")
        numara = int(es[2])
        iste(1 <= numara <= adet and numara not in kararlar
             and es[1] == ("YAYIN" if numara == 1 else "TOPARLA"), "onay denemesi")
        iste(ek is None or ek == es[4], "toparlama aynı teslimi gerektirir")
        ek = es[4]
        kararlar[numara] = dict(deneme=numara, yorum=metin, sahip=a["user"]["login"],
                                sahip_id=a["user"]["id"], ortam_id=e["id"], zaman=es[3])
    alt = utc(kabul["olusturma"])
    if "-rc." in tag:
        iste(ek == "ON-SURUM", "ön sürüm onayı")
    else:
        es = re.fullmatch(rf"P29 ({SAYI}) ({SAYI}) ({OZET}) ({OZET})", ek)
        iste(es, "P29 teslimi ve rapor özeti")
        islem_denetle(api, es[1], tag, sha, teslim=True)
        p29 = artefakt(api, bag, es[1], "p29-" + es[1])
        iste(str(p29["id"]) == es[2] and p29["sha256"] == es[3]
             and utc(p29["olusturma"]) >= alt, "P29 artefaktı")
        p29["rapor_sha256"] = es[4]
        alt = utc(p29["olusturma"])
    sonuc = [kararlar[i] for i in range(1, adet + 1)]
    an = simdi()
    for karar in sonuc:
        zaman = utc(karar["zaman"])
        iste(alt <= zaman <= an, "karar zamanı")
        if karar["deneme"] < adet:
            alt = deneme_denetle(api, run, karar["deneme"] + uretim - 1, sha, tag, uretim)
            iste(zaman <= alt, "geçmiş karar zamanı")
    iste(an - zaman <= timedelta(hours=1), "güncel sahip kararı gerekli")
    return kabul, p29, sonuc
