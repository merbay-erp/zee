#!/usr/bin/env python3
"""K-484. Yayın işinde imza denetiminden önce üç paketin kaynağını ve içeriğini eşle."""
import hashlib
import json
from pathlib import Path
import re
import runpy
import sys
import tomllib

HEDEFLER = {
    "linux-x86_64": "x86_64-unknown-linux-gnu",
    "macos-arm64": "aarch64-apple-darwin",
    "windows-x86_64": "x86_64-pc-windows-msvc",
}


def iste(kosul, hata):
    if not kosul:
        raise ValueError(hata)


def ozet(veri):
    return hashlib.sha256(veri).hexdigest()


ISLETIM = {"linux-x86_64": "Linux", "macos-arm64": "macOS", "windows-x86_64": "Windows"}


# K-496. Bu işte üretim paketi çalıştırılmaz. Aynı iş akışının kurulum
# raporundaki derleme kimliği, işletim sistemi ve ikili özetleri karşılaştırılır.
ORTAM = runpy.run_path(str(Path(__file__).with_name("calisma-ortami-denetle.py")))
EK_SISTEM = {"linux-x86_64": "ubuntu-24.04", "macos-arm64": "macos-15"}
MIMARI = {"Linux": "x86_64", "macOS": "arm64", "Windows": "AMD64"}


def tatbikat_denetle(dizin, ad, sistem, sha, surum, kararli, ozetler):
    yol = dizin / f"calisma-ortami-{sha}-{ad}"
    dosya = yol / "calisma-ortami.json"
    iste(not yol.is_symlink() and not dosya.is_symlink() and dosya.is_file(), "tatbikat raporu")
    rapor = json.loads(dosya.read_bytes(), object_pairs_hook=ORTAM["tekil_nesne"])
    iste(rapor["sema"] == "zee-calisma-ortami-1" and rapor["sonuc"] == "gecti"
         and rapor["git_sha"] == sha and rapor["mimari"] == MIMARI[sistem]
         and rapor["os"].startswith(sistem + "-")
         and {n: v["sha256"] for n, v in rapor["ikililer"].items()} == ozetler,
         "kurulum tatbikatı ve yayın ikilileri")
    for kayit in rapor["ikililer"].values():
        kitapliklar = kayit["dogrudan"]
        iste(isinstance(kitapliklar, list) and kitapliklar
             and all(isinstance(k, str) and k.strip() for k in kitapliklar), "sistem kitaplıkları")
    if ad == "ubuntu-24.04":
        iste(rapor["dagitim"] == {"id": "ubuntu", "surum": "24.04"}, "Ubuntu sürümü")
    if ad == "macos-15":
        iste(rapor["os"].startswith("macOS-15."), "macOS sürümü")
    if sistem == "Windows":
        iste(rapor["crt_sozlesmesi"] == "statik-crt-import-yok", "Windows CRT")
        ORTAM["statik_crt_denetle"](rapor["ikililer"])
    prova = rapor["prova"]
    kimlik = ORTAM["derleme_kimligi"](json.dumps(prova["derleme"]).encode(), sha, surum)
    iste((kimlik["channel"] == "stable") == kararli, "etiket ve derleme kanalı")
    iste(prova["rust_araclari"] == "yok" and prova["program_ciktisi"] == "Dünyaya merhaba\n"
         and type(prova["program_exit"]) is int and prova["program_exit"] == 0
         and prova["lsp_initialize_shutdown_exit"] == "gecti" and prova["didOpen"] == "A001"
         and prova["lsp_cli_ayni_derleme"] is True, "program ve LSP tatbikatı")
    return kimlik


def paket(klasor, sha, surum, hedef):
    ek = ".exe" if hedef.endswith("-msvc") else ""
    adlar = ["dil" + ek, "dillsp" + ek]
    dosyalar = set(adlar) | {"GIT_SHA", "SHA256SUMS", "SHA256SUMS.zee-imza",
                             "sbom.spdx.json", "provenance.intoto.json"}
    iste(not klasor.is_symlink() and {p.name for p in klasor.iterdir()} == dosyalar
         and all(p.is_file() and not p.is_symlink() for p in klasor.iterdir()), "dosya kümesi")
    iste((klasor / "GIT_SHA").read_bytes() == (sha + "\n").encode(), "GIT_SHA")
    ozetler = {ad: ozet((klasor / ad).read_bytes()) for ad in adlar}
    toplam = (klasor / "SHA256SUMS").read_bytes()
    iste(toplam == "".join(f"{h}  {ad}\n" for ad, h in ozetler.items()).encode(), "SHA256SUMS")
    belge = json.loads((klasor / "provenance.intoto.json").read_bytes(), object_pairs_hook=ORTAM["tekil_nesne"])
    kayit = belge["predicate"]
    args = kayit["buildDefinition"]["externalParameters"]
    uri = f"git+https://github.com/merbay-erp/zee@{sha}"
    iste(kayit["buildDefinition"]["resolvedDependencies"] == [
        {"uri": uri, "digest": {"gitCommit": sha}}], "provenance deposu")
    iste(belge["_type"] == "https://in-toto.io/Statement/v1"
         and belge["predicateType"] == "https://slsa.dev/provenance/v1"
         and args["gitCommit"] == args["buildEnvironment"]["gitCommit"] == sha
         and args["platform"] == hedef and args["surum"] == surum
         and (not ek or args["crtLinkage"] == "static"), "provenance kaynağı")
    iste(belge["subject"] == [{"name": ad, "digest": {"sha256": h}} for ad, h in ozetler.items()]
         and kayit["zeeTekrarUretim"]["ikiTemizKlonEsit"] is True
         and kayit["runDetails"]["byproducts"] == [
             {"name": ad, "digest": {"sha256": ozet(toplam)}}
             for ad in ("SHA256SUMS", "SHA256SUMS.ikinci-klon")], "klon ve ikili özetleri")
    ag = json.loads((klasor / "sbom.spdx.json").read_bytes(), object_pairs_hook=ORTAM["tekil_nesne"])["@graph"]
    taban = f"https://zee-lang.dev/spdx/surum/{sha}"
    kok = [k for k in ag if k.get("spdxId") == f"{taban}/package/dil"]
    iste(len(kok) == 1 and kok[0]["software_packageVersion"] == surum
         and kok[0]["software_downloadLocation"] == uri
         and kok[0]["name"] == "dil" and kok[0]["type"] == "software_Package"
         and kok[0]["verifiedUsing"] == [
             {"type": "Hash", "algorithm": "sha256", "hashValue": ozet(sha.encode())}],
         "SBOM kaynağı")
    for ad, h in ozetler.items():
        kayitlar = [k for k in ag if k.get("spdxId") == f"{taban}/file/{ad}"]
        iste(len(kayitlar) == 1 and kayitlar[0]["name"] == ad and kayitlar[0]["type"] == "software_File"
             and kayitlar[0]["verifiedUsing"] == [
                 {"type": "Hash", "algorithm": "sha256", "hashValue": h}], "SBOM ikilisi")
    return ozetler


def denetle(dizin, tatbikat, sha, etiket, surum):
    iste(re.fullmatch("[0-9a-f]{40}", sha), "kaynak SHA")
    es = re.fullmatch(r"v([0-9]+\.[0-9]+\.[0-9]+)(-[0-9A-Za-z.-]+)?", etiket)
    iste(es and (surum == etiket[1:] or (es[2] and surum == es[1] + "-dev")), "etiket ve sürüm")
    beklenen = {f"surum-{sha}-{ad}": hedef for ad, hedef in HEDEFLER.items()}
    iste({p.name for p in dizin.iterdir()} == set(beklenen), "üç platformun artefakt kümesi")
    ortamlar = set(ISLETIM.values()) | set(EK_SISTEM.values())
    iste({p.name for p in tatbikat.iterdir()} == {f"calisma-ortami-{sha}-{a}" for a in ortamlar},
         "tatbikat kümesi")
    ortak = None
    for ad, hedef in HEDEFLER.items():
        ozetler = paket(dizin / f"surum-{sha}-{ad}", sha, surum, hedef)
        for ortam in (ISLETIM[ad], EK_SISTEM.get(ad)):
            if ortam is None:
                continue
            kimlik = tatbikat_denetle(tatbikat, ortam, ISLETIM[ad], sha, surum, es[2] is None, ozetler)
            iste(ortak is None or ortak == kimlik, "platformların derleme kimlikleri farklı")
            ortak = kimlik


if __name__ == "__main__":
    cargo = Path(__file__).resolve().parents[1] / "compiler/Cargo.toml"
    try:
        denetle(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4],
                tomllib.loads(cargo.read_text(encoding="utf-8"))["package"]["version"])
    except (OSError, ValueError, KeyError, IndexError, TypeError, AttributeError) as exc:
        sys.exit(f"Yayın reddedildi ({exc})")
    print("Üç platformun kaynak, sürüm ve ikili özetleri eşleşti. Yayıncı imzaları ayrıca doğrulanmalı.")
