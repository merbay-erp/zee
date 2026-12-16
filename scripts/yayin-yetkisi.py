#!/usr/bin/env python3
"""K-507. Yerel kapı sonucunu ve etiket yetkisini ayrı bir imza alanında doğrula."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"
KORUMA = runpy.run_path(str(SCRIPTS / "yayin-koruma.py"))
API = KORUMA["api"]
DEPO = KORUMA["DEPO"]
SAHIP = KORUMA["SAHIP"]
ALAN = "zee-rc-etiket-v1"
GIT = runpy.run_path(str(SCRIPTS / "rc-kaniti.py"))["identity"]
CI = {
    "ci": {"test (ubuntu-24.04)", "test (macos-latest)", "test (windows-latest)"},
    "tedarik": {"rust-bagimliliklari", "sir-taramasi"},
    "acik-depo": {"urun-gizliligi"},
}


def iste(ok, neden):
    if not ok:
        raise ValueError(neden)


def tekil(ciftler):
    d = dict(ciftler)
    iste(len(d) == len(ciftler), "yinelenen JSON alanı")
    return d


def oku(veri):
    return json.loads(veri, object_pairs_hook=tekil, parse_constant=lambda _: iste(False, "JSON sayı"))


def kodla(veri):
    return json.dumps(veri, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def ozet(veri):
    return hashlib.sha256(veri).hexdigest()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, timeout=30).decode().strip()


def etiket_denetle(ad):
    iste(re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:-rc\.[0-9]+)?", ad), "sürüm etiketi")


def ci_denetle(sha, api=API):
    # Aynı SHA'ya sonradan gelen etiket CI'ı, master üzerindeki kabulün yerine geçemez.
    ids = {}
    for ad, beklenen in CI.items():
        yol = f".github/workflows/{ad}.yml"
        liste = api(f"/actions/workflows/{ad}.yml/runs?branch=master&event=push&head_sha={sha}&per_page=1")
        islem = liste["workflow_runs"][0]
        iste(islem["path"] == yol and islem["event"] == "push" and islem["head_branch"] == "master"
             and islem["head_sha"] == sha and islem["status"] == "completed"
             and islem["conclusion"] == "success" and islem["repository"]["full_name"] == DEPO,
             f"{ad} kaynak veya sonuç")
        kimlik, deneme = islem["id"], islem["run_attempt"]
        isler = api(f"/actions/runs/{kimlik}/attempts/{deneme}/jobs?per_page=100")
        iste(isler["total_count"] == len(isler["jobs"])
             and beklenen <= {j["name"] for j in isler["jobs"] if j["conclusion"] == "success"
                             and j["head_sha"] == sha and j["run_id"] == kimlik},
             f"{ad} zorunlu CI işleri")
        ids[ad] = [kimlik, deneme]
    return ids


def beyan(kaynak, etiket, manifest, ci):
    etiket_denetle(etiket)
    iste(re.fullmatch("[0-9a-f]{64}", manifest), "RC manifest SHA-256")
    return dict(sema=ALAN, depo=DEPO, kaynak=kaynak, etiket=etiket, manifest_sha256=manifest,
                kapi="surum-adayi", sonuc="gecti", ci=ci, karar="etikete-izin", sahip=SAHIP)


def dogrula(metin, kaynak, etiket, ci, acik):
    # Yalnız güvenilen yerel kapı imzacısı. Etiketin içinden açık anahtar alınmaz.
    iste(re.fullmatch(r"ssh-ed25519 [A-Za-z0-9+/]{68}", acik), "RC imzacısı tanımsız")
    zarf = oku(metin)
    veri = beyan(kaynak, etiket, zarf["beyan"]["manifest_sha256"], ci)
    iste(kodla(zarf["beyan"]) == kodla(veri) and set(zarf) == {"beyan", "imza"}, "RC kabul bağları")
    with tempfile.TemporaryDirectory() as gecici:
        izin, imza = Path(gecici) / "izin", Path(gecici) / "imza"
        izin.write_text(f"{SAHIP} {acik}\n", encoding="ascii")
        imza.write_bytes(base64.b64decode(zarf["imza"], validate=True))
        subprocess.run(["ssh-keygen", "-Y", "verify", "-f", izin, "-I", SAHIP, "-n", ALAN, "-s", imza],
                       input=kodla(veri), check=True, timeout=20, stdout=subprocess.DEVNULL)
    return ozet(kodla(zarf))


def imzaci(acik, api=API):
    iste(re.fullmatch(r"ssh-ed25519 [A-Za-z0-9+/]{68}", acik), "açık RC anahtarı")
    kayit = api("/actions/variables/ZEE_RC_ACIK_ANAHTAR")
    iste(kayit["name"] == "ZEE_RC_ACIK_ANAHTAR" and kayit["value"] == acik,
         "yerel ve depodaki RC imzacıları farklı")


def yerel(args):
    iste(not os.getenv("GITHUB_ACTIONS") and Path.cwd().resolve() == ROOT, "yerel depo kökü")
    kaynak = GIT(ROOT)
    iste(args.sha == kaynak["sha"] and args.onay == f"{args.etiket}@{args.sha}", "açık etiket izni")
    etiket_denetle(args.etiket)
    iste(args.paket.is_absolute() and re.fullmatch("[0-9a-f]{64}", args.ozet), "dış paket ve özet")
    # Mevcut kapı dış paketi testlerden önce ve sonra doğrular. Başarı taklidi için
    # harici exit, günlük, JSON sonucu veya atlama parametresi kabul edilmez.
    subprocess.run(["bash", "scripts/guvenlik-kapisi.sh", "--surum-adayi",
                    "--rc-kanit", args.paket, "--rc-kanit-sha256", args.ozet], check=True)
    KORUMA["denetle"](API)
    ci = ci_denetle(args.sha)
    iste(GIT(ROOT) == kaynak and API("/commits/master")["sha"] == args.sha, "kaynak değişti")
    veri = beyan(kaynak, args.etiket, args.ozet, ci)
    # Yalnız açık anahtar yolu. İmzalama yerel imza aracısında kalır.
    acik = args.acik.read_text(encoding="ascii").strip()
    imzaci(acik)
    imza = subprocess.check_output(["ssh-keygen", "-Y", "sign", "-f", args.acik, "-n", ALAN],
                                   input=kodla(veri), timeout=120)
    zarf = kodla({"beyan": veri, "imza": base64.b64encode(imza).decode()})
    dogrula(zarf, kaynak, args.etiket, ci, acik)
    with args.cikti.open("xb") as dosya:
        dosya.write(zarf + b"\n")


def kaynak_denetle(env, api=API):
    sha, etiket = env["GITHUB_SHA"], env["GITHUB_REF_NAME"]
    etiket_denetle(etiket)
    iste(env["GITHUB_REPOSITORY"] == DEPO and env["GITHUB_REF"] == f"refs/tags/{etiket}"
         and env["GITHUB_EVENT_NAME"] == "push" and env["GITHUB_ACTOR_ID"] == str(KORUMA["SAHIP_ID"])
         and env["GITHUB_ACTOR"] == env["GITHUB_TRIGGERING_ACTOR"] == SAHIP, "yetkili etiket olayı")
    olay = oku(Path(env["GITHUB_EVENT_PATH"]).read_bytes())
    iste(olay["created"] is True and olay["deleted"] is False and olay["ref"] == env["GITHUB_REF"]
         and KORUMA["sahip_mi"](olay["sender"]), "yeni etiket olayı")
    kaynak = GIT(ROOT)
    iste(kaynak["sha"] == sha and api(f"/commits/{etiket}")["sha"] == sha, "kaynak ve etiket")
    ref = api(f"/git/ref/tags/{etiket}")["object"]
    iste(ref["type"] == "tag" and ref["sha"] == git("rev-parse", env["GITHUB_REF"]), "açıklamalı etiket")
    nesne = api("/git/tags/" + ref["sha"])
    iste(nesne["tag"] == etiket and nesne["object"]["type"] == "commit"
         and nesne["object"]["sha"] == sha, "etiket nesnesi")
    return kaynak, dogrula(nesne["message"], kaynak, etiket, ci_denetle(sha, api),
                          env.get("ZEE_RC_ACIK_ANAHTAR", ""))


def main():
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    for key in ("sha", "etiket", "ozet", "onay"):
        p.add_argument("--" + key, required=True)
    for key in ("paket", "acik", "cikti"):
        p.add_argument("--" + key, type=Path, required=True)
    yerel(p.parse_args())


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, IndexError, TypeError, subprocess.SubprocessError,
            KORUMA["Engel"]) as hata:
        sys.exit(f"BLOCKED — {hata}")
