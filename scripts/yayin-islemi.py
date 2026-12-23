#!/usr/bin/env python3
"""K-508. Doğrulanmış yayın makbuzunu oku. Yazma yalnız yayın işinin iki aşamasındadır."""
import argparse
from http.client import HTTPException
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import time
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import build_opener, HTTPRedirectHandler, Request

SCRIPTS = Path(__file__).resolve().parent
YETKI = runpy.run_path(str(SCRIPTS / "yayin-yetkisi.py"))
OMUR = runpy.run_path(str(SCRIPTS / "yayin-omru.py"))
ARSIV = runpy.run_path(str(SCRIPTS / "yayin-arsivleri.py"))
KORUMA = YETKI["KORUMA"]
DEPO, DEPO_ID = KORUMA["DEPO"], KORUMA["DEPO_ID"]
iste, oku, kodla, ozet = (YETKI[k] for k in ("iste", "oku", "kodla", "ozet"))
KOK = f"https://api.github.com/repos/{DEPO}"
YUKLE = f"https://uploads.github.com/repos/{DEPO}"
BAYT = "application/octet-stream"
MAKBUZ = r"ZEE-MAKBUZ-[1-9][0-9]*\.json"
MAKBUZ_SINIRI = 256 * 1024


class YonlendirmeYok(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def http(yol, yontem="GET", veri=None, *, sinir=None):
    # GitHub'ın yalnız ikili indirmedeki 302 yanıtını izle. Ayrı istekte belirteç yok.
    yukle = type(veri) is bytes
    adres = (YUKLE if yukle else KOK) + yol
    baslik = {"Accept": BAYT if sinir is not None else "application/vnd.github+json",
              "X-GitHub-Api-Version": "2026-03-10", "User-Agent": "zee-yayin"}
    if os.getenv("GITHUB_ACTIONS") == "true" and os.getenv("GH_TOKEN"):
        baslik["Authorization"] = "Bearer " + os.environ["GH_TOKEN"]
    if yontem != "GET":
        iste("Authorization" in baslik and yontem in ("POST", "PATCH"), "iş erişimi gerekli")
        baslik["Content-Type"] = BAYT if yukle else "application/json"
        if not yukle:
            veri = kodla(veri)
    istek = Request(adres, headers=baslik, data=veri, method=yontem)
    ac = build_opener(YonlendirmeYok()).open
    try:
        try:
            yanit = ac(istek, timeout=90)
        except HTTPError as hata:
            with hata:
                if hata.code != 302 or sinir is None or yontem != "GET":
                    raise
                url = hata.headers["Location"]
                hedef = urlsplit(url)
                iste(hedef.scheme == "https" and hedef.netloc in (
                    "release-assets.githubusercontent.com", "objects.githubusercontent.com",
                    "github-releases.githubusercontent.com"), "beklenmeyen dosya yönlendirmesi")
            yanit = ac(Request(url, headers={"Accept": BAYT}), timeout=90)
        with yanit:
            iste(yanit.status == (201 if yontem == "POST" else 200), "GitHub yanıt kodu")
            limit = sinir if sinir is not None else 8 * 1024 * 1024
            ham = yanit.read(limit + 1)
            iste(len(ham) <= limit, "GitHub yanıt boyutu")
            return ham if sinir is not None else oku(ham)
    except (OSError, HTTPException) as hata:
        # İmzalı yönlendirme URL'sini ve hata gövdesini günlüğe taşıma.
        raise ValueError(f"GitHub {yontem} başarısız ({getattr(hata, 'code', 'bağlantı')})") from None


def sayi(deger):
    iste(type(deger) is int and deger > 0, "pozitif kayıt kimliği")
    return deger


def sha256(deger):
    iste(re.fullmatch("[a-f0-9]{64}", deger), "SHA-256 biçimi")
    return deger


def bot(kisi):
    iste(kisi["login"] == "github-actions[bot]" and kisi["type"] == "Bot"
         and sayi(kisi["id"]) == 41898282, "GitHub Actions yayıncısı")


def baglar(kume, kimlik, onaylar):
    etiket = kume["etiket"]
    YETKI["etiket_denetle"](etiket)
    for deger in [kume["sha"], kume["tree"], kimlik["etiket_nesnesi"]]:
        iste(re.fullmatch("[0-9a-f]{40}", deger), "Git kimliği")
    sha256(kume["rc_sha256"])
    sha256(kimlik["master_sha256"])
    sha256(kimlik["manifest_sha256"])
    iste(kimlik["rc_acik"] and kimlik["imzaci"]["islem"] == "etkinlestir", "RC kaydı")
    kume_sha = ozet(kodla(kume))
    kabul, p29 = kimlik["kabul"], kimlik["p29"]
    iste(kume["sema"] == "zee-yayin-kumesi-1" and re.fullmatch("[1-5]", kume["run_attempt"])
         and kume["run_id"] == str(sayi(kabul["run_id"])), "özgün üretim")
    izin = kimlik["etiket_izni"]
    iste(sayi(izin["sahip_id"]) == KORUMA["SAHIP_ID"] and sayi(izin["ortam_id"])
         and izin["yorum"] == OMUR["etiket_yorumu"](kume), "etiket izni")
    karar = f"{kume['sha']} {kume_sha} {sayi(kabul['id'])} {sha256(kabul['sha256'])}"
    if "-rc." in etiket:
        iste(p29 is None, "ön sürüm P29 kararı taşıyamaz")
        karar += " ON-SURUM"
    else:
        iste(ozet(kodla(p29["raporlar"])) == p29["rapor_sha256"]
             and set(p29["raporlar"]) == set(ARSIV["PLATFORMLAR"])
             and all(kodla(r["kume"]) == kodla(kume) for r in p29["raporlar"].values()),
             "makbuzdaki P29 raporları veya küme farklı")
        karar += (f" P29 {sayi(p29['run_id'])} {sayi(p29['id'])}"
                  f" {sha256(p29['sha256'])} {sha256(p29['rapor_sha256'])}")
    # Süreli API geçmişi silindikten sonra da kayıtlı kararın bağlarını yeniden kur.
    iste(type(onaylar) is list and 1 <= len(onaylar) <= 50, "sahip onayları")
    ortam = sayi(onaylar[0]["ortam_id"])
    for deneme, onay in enumerate(onaylar, 1):
        islem = "YAYIN" if deneme == 1 else "TOPARLA"
        zaman = OMUR["utc"](onay["zaman"])
        if deneme > 1:
            iste(zaman >= OMUR["utc"](onaylar[deneme - 2]["zaman"]), "karar sırası")
        iste(sayi(onay["deneme"]) == deneme and onay["sahip"] == KORUMA["SAHIP"]
             and sayi(onay["sahip_id"]) == KORUMA["SAHIP_ID"] and sayi(onay["ortam_id"]) == ortam
             and onay["yorum"] == f"{islem} {deneme} {onay['zaman']} {karar}", "sahip kararı ve deneme")
    return dict(sema="zee-yayin-makbuzu-1", depo=DEPO, depo_id=DEPO_ID, kume=kume,
                kume_sha256=kume_sha, kimlik=kimlik)


def etiket_denetle(bag):
    kume = bag["kume"]
    etiket = kume["etiket"]
    nesne = bag["kimlik"]["etiket_nesnesi"]
    # GitHub var olan etikette target_commitish alanını yok sayar.
    ref = http(f"/git/ref/tags/{etiket}")["object"]
    iste(ref["type"] == "tag" and ref["sha"] == nesne, "etiket nesnesi")
    veri = http("/git/tags/" + nesne)
    zarf = oku(veri["message"])
    iste(veri["tag"] == etiket and veri["object"]["type"] == "commit"
         and veri["object"]["sha"] == kume["sha"]
         and ozet(kodla(zarf)) == kume["rc_sha256"], "etiket ve RC")
    commit = http("/git/commits/" + kume["sha"])
    iste(commit["sha"] == kume["sha"] and commit["tree"]["sha"] == kume["tree"], "kaynak ağacı")
    return zarf


def paketler(kume):
    iste(set(kume["paketler"]) == set(ARSIV["PLATFORMLAR"]), "üç paket")
    ozetler = {f"zee-{kume['etiket']}-{ad}.tar.gz": sha256(kume["paketler"][ad])
               for ad in ARSIV["PLATFORMLAR"]}
    liste = "".join(f"{ozetler[ad]}  {ad}\n" for ad in sorted(ozetler))
    ozetler[ARSIV["LISTE"]] = ozet(liste.encode("ascii"))
    return ozetler


def taslak(bag, ilk):
    etiket = bag["kume"]["etiket"]
    bag_ozet = ozet(kodla(dict(bag, ilk_onay=ilk)))
    return dict(tag_name=etiket, name=f"zee {etiket}", prerelease="-rc." in etiket,
                body="İmzalı resmî sürüm. Doğrulama için scripts/imza-dogrula.sh ve "
                     "docs/yayinci-anahtari-v1.txt dosyalarını kullanın. "
                     f"Sürüm notlarını docs/surumler.md içinde bulabilirsiniz. K-508 `{bag_ozet}`")


def liste(yol):
    try:
        return KORUMA["liste"](http, yol)
    except KORUMA["Engel"] as hata:
        raise ValueError("eksik yayın listesi") from hata


LISTE_DENEMESI = 13
LISTE_ARASI = 5


def yayin_oku(no, gizli, beklenen=None):
    """Yeni yazılan yayını kendi adresinden oku; yazının okumaya geç yansımasını bekle.

    Beklenen yalnız iki durumdur: kayıt henüz bulunamıyor (404) ya da görünür kılınan
    yayın henüz görünür ve değişmez okunmuyor. İkinci durumda yalnız kendi kaydımızın
    eski görünümü beklenir: kimlik, yayıncı ve içerik her okumada denetlenir.
    Başka her hata ve her farklı içerik beklenmeden döner.
    """
    for kalan in range(LISTE_DENEMESI, 0, -1):
        try:
            yayin = http(f"/releases/{no}")
        except ValueError as hata:
            if str(hata) != "GitHub GET başarısız (404)" or kalan == 1:
                raise
        else:
            if gizli or kalan == 1 or (yayin["draft"] is False and yayin["immutable"] is True
                                       and yayin["published_at"]):
                return yayin
            bot(yayin["author"])
            iste(sayi(yayin["id"]) == no and type(yayin["draft"]) is bool
                 and kodla({k: yayin[k] for k in beklenen}) == kodla(beklenen),
                 "yayın kimliği veya durum")
        time.sleep(LISTE_ARASI)


def yayin_bul(etiket):
    # /releases/tags/... taslakları göstermez. Yazma erişimiyle bütün sayfaları oku.
    aday = [r for r in liste("/releases") if r["tag_name"].casefold() == etiket.casefold()]
    iste(len(aday) <= 1, "aynı etikette birden çok yayın")
    return sayi(aday[0]["id"]) if aday else None


def yayin_denetle(yayin, no, beklenen, gizli):
    bot(yayin["author"])
    iste(sayi(yayin["id"]) == no and yayin["draft"] is gizli
         and kodla({k: yayin[k] for k in beklenen}) == kodla(beklenen), "yayın kimliği veya durum")
    if gizli:
        iste(yayin["upload_url"] == f"{YUKLE}/releases/{no}/assets{{?name,label}}"
             and yayin["published_at"] is None, "taslak yükleme adresi")
    else:
        iste(yayin["immutable"] is True and yayin["published_at"], "yayın değişmez değil")


def yazi_kabul(yayin, no, beklenen):
    """Görünür kılma yazısının yanıtı: yalnız kendi kaydımız olduğu denetlenir.

    Yanıt yazının sonucunu geç gösterebilir (K-528). Görünürlük ve değişmezlik bu
    yanıttan değil, ardından gelen sınırlı okumadan ve tam denetimden beklenir.
    """
    bot(yayin["author"])
    iste(sayi(yayin["id"]) == no and type(yayin["draft"]) is bool
         and kodla({k: yayin[k] for k in beklenen}) == kodla(beklenen), "yayın kimliği veya durum")


def varlik(kayit):
    bot(kayit["uploader"])
    ad = kayit["name"]
    sinir = MAKBUZ_SINIRI if re.fullmatch(MAKBUZ, ad) else ARSIV["SINIR"]
    iste(kayit["state"] == "uploaded" and sayi(kayit["size"]) <= sinir
         and kayit["digest"].startswith("sha256:"), "yükleme tamamlanmadı veya özet yok")
    return {"id": sayi(kayit["id"]), "bayt": kayit["size"], "sha256": sha256(kayit["digest"][7:])}


def envanter(no):
    varliklar = liste(f"/releases/{no}/assets")
    sonuc = {v["name"]: varlik(v) for v in varliklar}
    iste(len(varliklar) == len(sonuc) == len({v["id"] for v in varliklar}), "yinelenen yayın varlığı")
    return sonuc


def envanter_esit(no, beklenen):
    """Yüklenen dosyanın listeye geç yansımasını bekle; yabancı veya farklı kayıtta bekleme."""
    for kalan in range(LISTE_DENEMESI, 0, -1):
        gorunen = envanter(no)
        eksik_var = len(gorunen) < len(beklenen) and all(beklenen.get(ad) == v for ad, v in gorunen.items())
        if not eksik_var or kalan == 1:
            return gorunen == beklenen
        time.sleep(LISTE_ARASI)


def indir(var):
    veri = http(f"/releases/assets/{var['id']}", sinir=var["bayt"])
    iste(len(veri) == var["bayt"] and ozet(veri) == var["sha256"], "geri okunan varlık farklı")
    return veri


def ekle(no, ad, veri):
    # Aynı adla ikinci POST, silme ve üzerine yazma yok. Yanıt kaybında devam etme.
    yanit = http(f"/releases/{no}/assets?name={ad}", "POST", veri)
    kayit = varlik(yanit)
    iste(yanit["name"] == ad and kayit["bayt"] == len(veri)
         and kayit["sha256"] == ozet(veri), "yükleme yanıtı farklı")
    return kayit


def makbuz_adi(onay):
    return f"ZEE-MAKBUZ-{onay['deneme']}.json"


def makbuz(no, bag, onaylar, onceki):
    # Geçmiş denemelerin taslakta kalmış makbuzları da kimlik ve özetleriyle bağlanır.
    ham = kodla(dict(bag, yayin_id=no, onaylar=onaylar, varliklar=onceki))
    iste(len(ham) <= MAKBUZ_SINIRI, "makbuz boyutu")
    return ham


def denetle(no, bag, onaylar, kayitlar):
    dosyalar = paketler(bag["kume"])
    onceki = {}
    for ad, beklenen in dosyalar.items():
        if ad in kayitlar:
            iste(kayitlar[ad]["sha256"] == beklenen, "var olan paket farklı")
            onceki[ad] = kayitlar[ad]
    son = None
    for i, onay in enumerate(onaylar):
        ad = makbuz_adi(onay)
        if ad in kayitlar:
            ham = makbuz(no, bag, onaylar[:i + 1], onceki)
            iste(dosyalar.keys() <= onceki.keys() and ozet(ham) == kayitlar[ad]["sha256"],
                 "makbuz, onaylar veya kayıtlı dosyalar farklı")
            onceki[ad] = kayitlar[ad]
            son = dict(yayin_id=no, makbuz_sha256=ozet(ham), makbuz=ad)
    iste(onceki == kayitlar, "yabancı varlık")
    for kayit in kayitlar.values():
        indir(kayit)
    return son


def yayinla(kok, kume, kimlik, onaylar, son_kontrol, *, asama):
    """Yalnız aynı olayın kabulünden çağrılır. Hazırlık görünür yapamaz, son adım dosya ekleyemez."""
    iste(asama in ("hazirla", "tamamla"), "yayın aşaması")
    hazirla = asama == "hazirla"
    bag = baglar(kume, kimlik, onaylar)
    etiket = kume["etiket"]
    iste(os.environ["GITHUB_ACTIONS"] == "true" and os.environ["GITHUB_REPOSITORY"] == DEPO
         and os.environ["GITHUB_REPOSITORY_ID"] == DEPO_ID and os.environ["GITHUB_EVENT_NAME"] == "push"
         and os.environ["GITHUB_REF"] == "refs/tags/" + etiket and os.environ["GITHUB_SHA"] == kume["sha"]
         and os.environ["GITHUB_RUN_ID"] == kume["run_id"]
         and os.environ["GITHUB_RUN_ATTEMPT"] == str(onaylar[-1]["deneme"] + int(kume["run_attempt"]) - 1)
         and os.getenv("GH_TOKEN") and not os.getenv("ZEE_KORUMA_TOKEN"), "yayın işi ve erişim")
    dosyalar = paketler(kume)
    dizin = kok / "yayin"
    ARSIV["kume"](dizin, set(dosyalar))
    icerik = {}
    for ad, beklenen in dosyalar.items():
        with (dizin / ad).open("rb") as f:
            veri = f.read(ARSIV["SINIR"] + 1)
        iste(0 < len(veri) <= ARSIV["SINIR"] and ozet(veri) == beklenen, "yerel yayın dosyası")
        icerik[ad] = veri

    etiket_denetle(bag)
    beklenen = taslak(bag, onaylar[0])
    no = yayin_bul(etiket)
    yeni = no is None
    if yeni:
        iste(hazirla, "hazırlanmış taslak yok")
        yanit = http("/releases", "POST", dict(beklenen, target_commitish=kume["sha"], draft=True))
        no = sayi(yanit["id"])
        yayin_denetle(yanit, no, beklenen, True)
        # K-523: GitHub yeni taslağı listeye gecikmeyle yansıtır (v1.0.4 burada durdu).
        # Taslak önce kendi adresinden okunur, sonra liste sınırlı süre beklenir.
        # Listede başka bir kayıt görünürse beklemeden durulur.
        yayin_denetle(yayin_oku(no, True), no, beklenen, True)
        for kalan in range(LISTE_DENEMESI, 0, -1):
            gorunen = yayin_bul(etiket)
            if gorunen is not None or kalan == 1:
                break
            time.sleep(LISTE_ARASI)
        iste(gorunen == no, "tekil taslak oluşmadı")
    yol = f"/releases/{no}"
    # Bir okumanın görmesi sonrakinin de göreceğini garanti etmez.
    yayin = yayin_oku(no, True) if yeni else http(yol)
    gizli = yayin["draft"]
    iste(type(gizli) is bool, "yayın durumu")
    yayin_denetle(yayin, no, beklenen, gizli)
    kayitlar = envanter(no)
    sonuc = denetle(no, bag, onaylar, kayitlar)
    if gizli and hazirla:
        iste((yeni and not kayitlar) or (not yeni and len(onaylar) > 1), "yeni toparlama onayı gerekli")
        for ad, veri in icerik.items():
            if ad not in kayitlar:
                kayitlar[ad] = ekle(no, ad, veri)
        ad = makbuz_adi(onaylar[-1])
        if ad not in kayitlar:
            iste(envanter_esit(no, kayitlar), "makbuz öncesi dosyalar değişti")
            denetle(no, bag, onaylar, kayitlar)
            kayitlar[ad] = ekle(no, ad, makbuz(no, bag, onaylar, kayitlar))
        yayin_denetle(http(yol), no, beklenen, True)
        iste(yayin_bul(etiket) == no and envanter_esit(no, kayitlar), "taslak değişti")
        sonuc = denetle(no, bag, onaylar, kayitlar)

    iste(sonuc and (not gizli or sonuc["makbuz"] == makbuz_adi(onaylar[-1])), "son makbuz eksik")
    if not hazirla:
        # Karar geri çekilmişse, hazırlık çıkışı farklıysa veya kapı kapanmışsa PATCH yok.
        iste(son_kontrol(dict(sonuc)) is None, "son kontrol tamamlanmadı")
        if gizli:
            etiket_denetle(bag)
            yayin_denetle(http(yol), no, beklenen, True)
            iste(yayin_bul(etiket) == no and envanter_esit(no, kayitlar), "son denetimde taslak değişti")
            yazi_kabul(http(yol, "PATCH", {"draft": False}), no, beklenen)
            yayin_denetle(yayin_oku(no, False, beklenen), no, beklenen, False)
            iste(yayin_bul(etiket) == no and envanter_esit(no, kayitlar), "yayın kimliği veya dosyalar değişti")
            etiket_denetle(bag)
            denetle(no, bag, onaylar, kayitlar)
    return sonuc


def dogrula(no, beklenen):
    """Süreli Actions verisine başvurmadan, önceden kaydedilmiş dış özetle yalnız oku."""
    sayi(no)
    sha256(beklenen)
    yayin = http(f"/releases/{no}")
    iste(yayin["draft"] is False and yayin["immutable"] is True, "kalıcı yayın gerekli")
    kayitlar = envanter(no)
    aday = [v for ad, v in kayitlar.items() if re.fullmatch(MAKBUZ, ad) and v["sha256"] == beklenen]
    iste(len(aday) == 1, "makbuz bulunamadı")
    veri = oku(indir(aday[0]))
    onaylar = veri["onaylar"]
    bag = baglar(veri["kume"], veri["kimlik"], onaylar)
    yayin_denetle(yayin, no, taslak(bag, onaylar[0]), False)
    zarf = etiket_denetle(bag)
    kume, kimlik = bag["kume"], bag["kimlik"]
    # Bu tarihsel doğrulamada güven kökü dışarıdan verilen makbuz özetidir.
    # Canlı imzacı kaydı ve CI denetlenmeden bu imza yeni bir işleme yetki vermez.
    kaynak = dict(sha=kume["sha"], tree=kume["tree"], clean=True)
    rc = YETKI["dogrula"](zarf, kaynak, kume["etiket"], zarf["beyan"]["ci"], kimlik["rc_acik"],
                          kimlik["master_sha256"], kimlik["imzaci"])
    iste(rc == kume["rc_sha256"] and zarf["beyan"]["manifest_sha256"] == kimlik["manifest_sha256"],
         "RC imzası veya manifest bağı")
    son = denetle(no, bag, onaylar, kayitlar)
    iste(son and son["makbuz_sha256"] == beklenen, "nihai makbuz farklı")
    return son


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument("--yayin-id", type=int, required=True)
    p.add_argument("--makbuz-sha256", required=True)
    args = p.parse_args()
    try:
        print(kodla(dogrula(args.yayin_id, args.makbuz_sha256)).decode())
    except (OSError, KeyError, TypeError, ValueError, IndexError, AttributeError,
            subprocess.SubprocessError) as hata:
        sys.exit(f"BLOCKED — {hata}")
