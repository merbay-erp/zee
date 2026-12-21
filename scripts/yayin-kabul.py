#!/usr/bin/env python3
"""K-507. Değişmez yayın kümesi, üç sistem raporu ve ortamdaki sahip kararı."""
import os
import time
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tomllib

SCRIPTS = Path(__file__).resolve().parent
YETKI = runpy.run_path(str(SCRIPTS / "yayin-yetkisi.py"))
KORUMA = YETKI["KORUMA"]
KUME = runpy.run_path(str(SCRIPTS / "yayin-kumesi.py"))
ARSIV = runpy.run_path(str(SCRIPTS / "yayin-arsivleri.py"))
ISLEM = runpy.run_path(str(SCRIPTS / "yayin-islemi.py"))
OMUR = runpy.run_path(str(SCRIPTS / "yayin-omru.py"))
P29 = runpy.run_path(str(SCRIPTS / "p29-kabul.py"))
API, iste = YETKI["API"], YETKI["iste"]
oku, kodla, ozet = YETKI["oku"], YETKI["kodla"], YETKI["ozet"]
PLATFORMLAR = ARSIV["PLATFORMLAR"]


def kimlik(env, rc):
    tag = env["GITHUB_REF_NAME"]
    YETKI["etiket_denetle"](tag)
    return dict(sema="zee-yayin-kumesi-1", sha=env["GITHUB_SHA"], tree=YETKI["git"]("rev-parse", "HEAD^{tree}"),
                etiket=tag, run_id=env["GITHUB_RUN_ID"], run_attempt=env["GITHUB_RUN_ATTEMPT"], rc_sha256=rc)


def hedef(kok, bag, ad):
    return kok / "indirilen" / f"surum-{bag['sha']}-{ad}"


def imzalar(kok, bag):
    # İmza ile dosya adları arasındaki ilişki SHA256SUMS okunmadan önce sınanır.
    surum = tomllib.loads((SCRIPTS.parent / "compiler/Cargo.toml").read_text())["package"]["version"]
    KUME["denetle"](kok / "indirilen", kok / "tatbikat", bag["sha"], bag["etiket"], surum)
    for ad in PLATFORMLAR:
        subprocess.run(["bash", SCRIPTS / "imza-dogrula.sh", hedef(kok, bag, ad)], check=True, timeout=60)


def paket_bagi(kok, bag):
    imzalar(kok, bag)
    dizin = kok / "yayin"
    ARSIV["denetle"](kok / "indirilen", dizin, bag["sha"], bag["etiket"])
    paketler = {ad: ozet((dizin / f"zee-{bag['etiket']}-{ad}.tar.gz").read_bytes()) for ad in PLATFORMLAR}
    return dict(bag, paketler=paketler)


def kume_denetle(kok, bag, beklenen):
    yol = kok / "kume.json"
    iste(not yol.is_symlink() and yol.is_file() and yol.stat().st_size <= 4096, "küme dosyası")
    ham = yol.read_bytes()
    iste(ozet(ham) == beklenen, "onaylanan küme özeti farklı")
    beklenen_kume = paket_bagi(kok, bag)
    iste(kodla(beklenen_kume) == ham, "paketler, kaynak, etiket, RC veya çalışma farklı")
    return beklenen_kume


def raporlari_denetle(kok, kume, raporlar):
    iste(type(raporlar) is dict and set(raporlar) == set(PLATFORMLAR), "üç P29 raporu zorunlu")
    for ad in PLATFORMLAR:
        P29["denetle"](raporlar[ad], kume, ad, hedef(kok, kume, ad))


def islem_denetle(api, run, etiket, sha, teslim=False):
    iste(re.fullmatch(r"[1-9][0-9]*", run), "çalışma kimliği")
    veri = api(f"/actions/runs/{run}")
    tur = "workflow_dispatch" if teslim else "push"
    yol = "p29-teslim" if teslim else "surum-adayi"
    iste(type(veri["id"]) is int and type(veri["run_attempt"]) is int and veri["run_attempt"] > 0
         and str(veri["id"]) == run and veri["path"] == f".github/workflows/{yol}.yml"
         and veri["event"] == tur and veri["repository"]["full_name"] == YETKI["DEPO"]
         and veri["head_sha"] == sha and veri["head_branch"] == etiket
         and KORUMA["sahip_mi"](veri["actor"]) and KORUMA["sahip_mi"](veri["triggering_actor"]),
         "çalışma kökeni")
    if teslim:
        iste(veri["status"] == "completed" and veri["conclusion"] == "success"
             and veri["run_attempt"] == 1, "P29 teslim işi")
    return str(veri["run_attempt"])


def teslim(kok, env, api=API):
    # İş yalnız veri taşır. Etiket olayının kimliği ayrı, teslimin kimliği ayrıdır.
    iste(env["GITHUB_EVENT_NAME"] == "workflow_dispatch" and env["GITHUB_RUN_ATTEMPT"] == "1"
         and env["GITHUB_ACTOR_ID"] == str(KORUMA["SAHIP_ID"])
         and env["GITHUB_REPOSITORY"] == YETKI["DEPO"], "teslim sahibi")
    tag, sha = env["GITHUB_REF_NAME"], env["GITHUB_SHA"]
    YETKI["etiket_denetle"](tag)
    iste(env["GITHUB_REF"] == "refs/tags/" + tag and "-rc." not in tag, "kararlı etiket gerekli")
    run = env["URETIM"]
    attempt = islem_denetle(api, run, tag, sha)
    iste(attempt == env["DENEME"], "teslim yalnız kümeyi üreten deneme için")
    ham = (kok / "kume.json").read_bytes()
    kume_sha = ozet(ham)
    bag = kimlik({**env, "GITHUB_RUN_ID": run, "GITHUB_RUN_ATTEMPT": attempt}, oku(ham)["rc_sha256"])
    kabul = OMUR["kabul_artefakti"](api, bag)
    kume = kume_denetle(kok, bag, kume_sha)
    raporlar = oku(env["RAPORLAR"])
    raporlari_denetle(kok, kume, raporlar)
    rapor_zamani(raporlar, kabul, OMUR["simdi"]())
    veri = kodla(raporlar)
    with (kok.parent / "raporlar.json").open("xb") as f:
        f.write(veri)
    with open(env["GITHUB_STEP_SUMMARY"], "a") as f:
        print("Üç sistem raporu denetlendi. Sahip incelemesi bekleniyor.\n\n"
              f"Küme `{kume_sha}` · Teslim `{env['GITHUB_RUN_ID']}` · Raporlar `{ozet(veri)}`", file=f)


def rapor_zamani(raporlar, kabul, son):
    for rapor in raporlar.values():
        zaman = OMUR["utc"](rapor["utc"].removesuffix("+00:00") + "Z")
        iste(OMUR["utc"](kabul["olusturma"]) <= zaman <= son, "P29 kayıt zamanı küme ömrünün dışında")


def son(kok, bag, kume_sha, env, api=API):
    kabul, p29, onaylar = OMUR["kararlar"](api, bag, kume_sha, env, islem_denetle)
    kume = kume_denetle(kok, bag, kume_sha)
    if p29:
        rapor = kok.parent / "teslim" / "raporlar.json"
        iste(rapor.is_file() and not rapor.is_symlink() and rapor.stat().st_size <= 65535, "P29 kayıtları")
        ham = rapor.read_bytes()
        iste(ozet(ham) == p29["rapor_sha256"], "P29 onay özeti farklı")
        raporlar = oku(ham)
        iste(kodla(raporlar) == ham, "P29 teslimi kanonik olmalı")
        raporlari_denetle(kok, kume, raporlar)
        p29["raporlar"] = raporlar
        rapor_zamani(raporlar, kabul, OMUR["utc"](p29["olusturma"]))
    iste(api("/commits/" + bag["etiket"])["sha"] == bag["sha"], "etiket son denetimi")
    return kume, kabul, p29, onaylar


def korumalari_denetle(okuyucu):
    KORUMA["denetle"](okuyucu)
    KORUMA["degismezlik"](okuyucu)


def baglar(kok, env, bag):
    kume, kabul, p29, onaylar = son(kok, bag, env["KUME_SHA"], env, api=API)
    beyan = YETKI["etiket_beyani"](env, bag["rc_sha256"])
    kimlik = dict(etiket_izni=OMUR["etiket_izni"](API, bag, env["ETIKET_IZNI"]),
                  etiket_nesnesi=YETKI["git"]("rev-parse", env["GITHUB_REF"]),
                  kabul=kabul, p29=p29, master_sha256=beyan["master_sha256"],
                  imzaci=beyan["imzaci"], manifest_sha256=beyan["manifest_sha256"],
                  rc_acik=env["ZEE_RC_ACIK_ANAHTAR"])
    return kume, kimlik, onaylar


def kontrol_ozeti(veri, asama, zaman, taslak):
    return ozet(kodla([veri, asama, zaman, taslak]))


def kontrol_denetle(env, veri, asama, taslak):
    zaman = int(env["KONTROL_ZAMANI"])
    iste(0 <= time.time() - zaman <= 300 and
         kontrol_ozeti(veri, asama, zaman, taslak) == env["KONTROL"],
         "koruma denetimi bayat veya farklı işleme ait")


def yayin(komut, env, kok, bag, okuyucu):
    if komut in ("once", "son"):
        zaman = int(time.time())
        korumalari_denetle(okuyucu)
    veri = baglar(kok, env, bag)
    if komut in ("once", "son"):
        # Uygulama belirteci yalnız bu ayrı süreçte bulunur. Sonuç bir sonraki
        # adımın aşamasına, kabulüne ve varsa hazırlanmış uzak makbuzuna bağlıdır.
        asama = "hazirla" if komut == "once" else "tamamla"
        taslak = None if komut == "once" else oku(env["TASLAK"])
        cikti(env, "zaman", zaman)
        cikti(env, "kontrol", kontrol_ozeti(veri, asama, zaman, taslak))
        return

    iste(komut in ("hazirla", "tamamla") and "ZEE_KORUMA_TOKEN" not in env, "yalnız yayın işi")
    taslak = None if komut == "hazirla" else oku(env["TASLAK"])
    kontrol_denetle(env, veri, komut, taslak)

    def son_kontrol(uzak):
        iste(kodla(taslak) == kodla(uzak), "hazırlanan makbuz değişti")
        kaynak, rc = YETKI["kaynak_denetle"](env)
        iste(rc == bag["rc_sha256"] and kaynak["tree"] == bag["tree"], "son RC veya ağaç değişti")
        kontrol_denetle(env, baglar(kok, env, bag), komut, uzak)

    sonuc = ISLEM["yayinla"](kok, *veri, son_kontrol, asama=komut)
    if komut == "hazirla":
        cikti(env, "taslak", kodla(sonuc).decode())
    # PATCH yanıtı kaybolsa da yetkili operatörün karşılaştıracağı dış özet hazırdır.
    durum = ("Hazırlık makbuzu · görünürlük doğrulanmadı" if komut == "hazirla"
             else "Doğrulanan yayın ve kalıcı makbuz")
    with open(env["GITHUB_STEP_SUMMARY"], "a") as f:
        print(f"{durum}\n\n`{kodla(sonuc).decode()}`", file=f)


def cikti(env, ad, deger):
    with open(env["GITHUB_OUTPUT"], "a") as f:
        print(f"{ad}={deger}", file=f)


def main(komut, env):
    okuyucu = None
    if komut in ("on", "once", "son"):
        okuyucu = KORUMA["koruma_okuyucusu"](env)
    kok = Path(env["RUNNER_TEMP"]) / "kabul"
    if komut == "teslim":
        teslim(kok, env)
        return
    kaynak, rc = YETKI["kaynak_denetle"](env)
    # Küme, kendisini üreten denemeyle anılır. Yayın işi yeniden denense de bu değer değişmez.
    uretim = env["GITHUB_RUN_ATTEMPT"] if komut in ("on", "muhur") else env["URETIM_DENEME"]
    bag = kimlik({**env, "GITHUB_RUN_ATTEMPT": uretim}, rc)
    if komut in ("on", "muhur"):
        iste(komut == "muhur" or uretim == "1", "etiket yetkisi yinelenemez")
        OMUR["uretim_denemesi"](API, bag)
        izin = OMUR["etiket_izni"](API, bag, None if komut == "on" else env["ETIKET_IZNI"])
    iste(kaynak["tree"] == bag["tree"], "ağaç kimliği")
    if komut == "on":
        korumalari_denetle(okuyucu)
        cikti(env, "rc", rc)
        cikti(env, "izin", OMUR["izin_kaydi"](izin))
        return
    iste(env["ON_RC"] == rc, "etiket öncesi RC yetkisi farklı")
    if komut == "muhur":
        veri = kodla(paket_bagi(kok, bag))
        with (kok / "kume.json").open("xb") as f:
            f.write(veri)
        cikti(env, "kume", ozet(veri))
        with open(env["GITHUB_STEP_SUMMARY"], "a") as f:
            print(f"Yayın kümesi SHA-256 `{ozet(veri)}`\n\n```json\n{veri.decode()}\n```", file=f)
    elif komut == "onay":
        OMUR["etiket_izni"](API, bag, env["ETIKET_IZNI"])
        _, p29, _ = OMUR["kararlar"](API, bag, env["KUME_SHA"], env, islem_denetle)
        cikti(env, "teslim", p29["run_id"] if p29 else "")
        cikti(env, "rapor_id", p29["id"] if p29 else "")
    elif komut in ("once", "hazirla", "son", "tamamla"):
        yayin(komut, env, kok, bag, okuyucu)
    else:
        raise ValueError("tanımsız denetim")


if __name__ == "__main__":
    try:
        main(sys.argv[1], os.environ)
    except (OSError, KeyError, ValueError, IndexError, TypeError, AttributeError,
            subprocess.SubprocessError, KORUMA["Engel"]) as hata:
        sys.exit(f"BLOCKED — {hata}")
