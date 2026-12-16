#!/usr/bin/env python3
"""K-507. Değişmez yayın kümesi, üç sistem raporu ve ortamdaki sahip kararı."""
import os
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


def sahip_onayi(api, bag, kume_sha):
    # Aynı run'ın eski denemesindeki yorum başka bir kume.json özeti taşır.
    iste(re.fullmatch("[0-9a-f]{64}", kume_sha), "geçersiz küme özeti")
    ortam = api("/environments/" + KORUMA["ORTAM"])
    onaylar = api(f"/actions/runs/{bag['run_id']}/approvals")
    aday = [a for a in onaylar if any(e["id"] == ortam["id"] and e["name"] == KORUMA["ORTAM"]
                                     for e in a["environments"])]
    iste(len(aday) == 1 and aday[0]["state"] == "approved" and KORUMA["sahip_mi"](aday[0]["user"]),
         "tek açık sahip onayı gerekli")
    metin = aday[0]["comment"]
    if "-rc." in bag["etiket"]:
        iste(metin == f"ON-SURUM {kume_sha}", "ön sürüm onayı")
        return None, None
    es = re.fullmatch(rf"P29 {kume_sha} ([1-9][0-9]*) ([0-9a-f]{{64}})", metin)
    iste(es, "sahip kararı küme ve üç rapora bağlanmalı")
    islem_denetle(api, es[1], bag["etiket"], bag["sha"], teslim=True)
    return es[1], es[2]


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
    ham = (kok / "kume.json").read_bytes()
    kume_sha = ozet(ham)
    bag = kimlik({**env, "GITHUB_RUN_ID": run, "GITHUB_RUN_ATTEMPT": attempt}, oku(ham)["rc_sha256"])
    kume = kume_denetle(kok, bag, kume_sha)
    raporlar = oku(env["RAPORLAR"])
    raporlari_denetle(kok, kume, raporlar)
    veri = kodla(raporlar)
    with (kok.parent / "raporlar.json").open("xb") as f:
        f.write(veri)
    with open(env["GITHUB_STEP_SUMMARY"], "a") as f:
        print("Üç sistem raporu denetlendi. Sahip incelemesi bekleniyor.\n\n"
              f"Küme `{kume_sha}` · Teslim `{env['GITHUB_RUN_ID']}` · Raporlar `{ozet(veri)}`", file=f)


def son(kok, bag, kume_sha, api=API):
    KORUMA["denetle"](api)
    iste(islem_denetle(api, bag["run_id"], bag["etiket"], bag["sha"]) == bag["run_attempt"],
         "üretim denemesi farklı")
    run, rapor_sha = sahip_onayi(api, bag, kume_sha)
    kume = kume_denetle(kok, bag, kume_sha)
    if run:
        rapor = kok.parent / "teslim" / "raporlar.json"
        iste(rapor.is_file() and not rapor.is_symlink() and rapor.stat().st_size <= 65535, "P29 kayıtları")
        ham = rapor.read_bytes()
        iste(ozet(ham) == rapor_sha, "P29 onay özeti farklı")
        raporlari_denetle(kok, kume, oku(ham))
    iste(api("/commits/" + bag["etiket"])["sha"] == bag["sha"], "etiket son denetimi")


def cikti(env, ad, deger):
    with open(env["GITHUB_OUTPUT"], "a") as f:
        print(f"{ad}={deger}", file=f)


def main(komut, env):
    if komut in ("on", "son"):
        okuyucu = KORUMA["koruma_okuyucusu"](env)
    kok = Path(env["RUNNER_TEMP"]) / "kabul"
    if komut == "teslim":
        teslim(kok, env)
        return
    kaynak, rc = YETKI["kaynak_denetle"](env)
    bag = kimlik(env, rc)
    iste(kaynak["tree"] == bag["tree"], "ağaç kimliği")
    if komut == "on":
        KORUMA["denetle"](okuyucu)
        cikti(env, "rc", rc)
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
        run, _ = sahip_onayi(API, bag, env["KUME_SHA"])
        cikti(env, "teslim", run or "")
    elif komut == "son":
        son(kok, bag, env["KUME_SHA"], api=okuyucu)
    else:
        raise ValueError("tanımsız denetim")


if __name__ == "__main__":
    try:
        main(sys.argv[1], os.environ)
    except (OSError, KeyError, ValueError, IndexError, TypeError, AttributeError,
            subprocess.SubprocessError, KORUMA["Engel"]) as hata:
        sys.exit(f"BLOCKED — {hata}")
