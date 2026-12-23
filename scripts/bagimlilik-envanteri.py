#!/usr/bin/env python3
"""K-539 (AUD-015): `dil` paketinin hedef başına Rust bağımlılık envanteri.

`Cargo.lock` çözümünü üç yayın hedefi için ayrı ayrı okur ve her paketin o
hedefte çalışma zamanına mı yoksa yalnız derlemeye mi girdiğini yazar.
  scripts/bagimlilik-envanteri.py --yaz | --denetle
Ağ gerektirmemesi için `--cevrimdisi` verilebilir (kaynaklar önbellekteyse).
"""

import argparse
import json
from pathlib import Path
import subprocess
import sys

KOK = Path(__file__).resolve().parent.parent
MANIFEST = KOK / "compiler" / "Cargo.toml"
CIKTI = KOK / "docs" / "bagimlilik-envanteri-v1.tsv"
HEDEFLER = (("linux", "x86_64-unknown-linux-gnu"), ("macos", "aarch64-apple-darwin"),
            ("windows", "x86_64-pc-windows-msvc"))
KOK_PAKET = "dil"


def metadata(hedef, cevrimdisi):
    komut = ["cargo", "metadata", "--locked", "--format-version", "1",
             "--manifest-path", str(MANIFEST), "--filter-platform", hedef]
    if cevrimdisi:
        komut.append("--offline")
    sonuc = subprocess.run(komut, capture_output=True, text=True, check=False)
    if sonuc.returncode != 0:
        raise SystemExit(f"cargo metadata başarısız ({hedef}):\n{sonuc.stderr.strip()}")
    return json.loads(sonuc.stdout)


def kaynak_turu(paket):
    kaynak = paket.get("source")
    if kaynak is None:
        return "yerel" if paket["name"] == KOK_PAKET else "yama"
    if kaynak.startswith("registry+https://github.com/rust-lang/crates.io-index"):
        return "crates-io"
    raise SystemExit(f"beklenmeyen paket kaynağı: {paket['name']} {kaynak}")


def hedef_siniflari(veri):
    """Kökten erişilen her paket: yalnız normal kenarlarla → calisma; yolunda
    bir derleme (build) kenarı varsa → derleme. Geliştirme kenarları sayılmaz."""
    dugumler = {d["id"]: d for d in veri["resolve"]["nodes"]}
    paketler = {p["id"]: p for p in veri["packages"]}
    kok = veri["resolve"]["root"]
    if paketler[kok]["name"] != KOK_PAKET:
        raise SystemExit("kök paket beklenen `dil` değil")
    sinif = {}
    yigin = [(kok, "calisma")]
    while yigin:
        kimlik, tur = yigin.pop()
        onceki = sinif.get(kimlik)
        if onceki == "calisma" or onceki == tur:
            continue
        sinif[kimlik] = tur
        for bagimlilik in dugumler[kimlik]["deps"]:
            turler = {k["kind"] for k in bagimlilik["dep_kinds"]}
            if None in turler:
                yigin.append((bagimlilik["pkg"], tur))
            elif "build" in turler:
                yigin.append((bagimlilik["pkg"], "derleme"))
    return {(paketler[k]["name"], paketler[k]["version"]): (tur, paketler[k]) for k, tur in sinif.items()}


def uret(cevrimdisi):
    tablolar = {ad: hedef_siniflari(metadata(ucgen, cevrimdisi)) for ad, ucgen in HEDEFLER}
    anahtarlar = sorted(set().union(*tablolar.values()))
    satirlar = []
    sayim = {ad: {"calisma": 0, "derleme": 0} for ad, _ in HEDEFLER}
    for anahtar in anahtarlar:
        paket = next(t[anahtar][1] for t in tablolar.values() if anahtar in t)
        if paket["name"] == KOK_PAKET:
            continue
        hucreler = []
        for ad, _ in HEDEFLER:
            tur = tablolar[ad].get(anahtar, ("-",))[0]
            if tur != "-":
                sayim[ad][tur] += 1
            hucreler.append(tur)
        lisans = (paket.get("license") or "-").replace("\t", " ")
        satirlar.append("\t".join([anahtar[0], anahtar[1], kaynak_turu(paket), lisans, *hucreler]))
    baslik = ["# zee-bagimlilik-envanteri-1",
              "# kaynak: compiler/Cargo.lock; üretim: scripts/bagimlilik-envanteri.py --yaz",
              "# hedefler: " + ", ".join(f"{ad}={ucgen}" for ad, ucgen in HEDEFLER)]
    baslik += [f"# {ad}: {sayim[ad]['calisma']} çalışma zamanı, {sayim[ad]['derleme']} yalnız derleme"
               for ad, _ in HEDEFLER]
    baslik.append("# not: proc-macro paketleri normal kenarla gelir; çalışma zamanı sütunu üst sınırdır")
    baslik.append("# paket\tsürüm\tkaynak\tlisans\t" + "\t".join(ad for ad, _ in HEDEFLER))
    return "\n".join(baslik + satirlar) + "\n"


def main():
    ayristirici = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    kip = ayristirici.add_mutually_exclusive_group(required=True)
    kip.add_argument("--yaz", action="store_true")
    kip.add_argument("--denetle", action="store_true")
    ayristirici.add_argument("--cevrimdisi", action="store_true")
    secenekler = ayristirici.parse_args()
    metin = uret(secenekler.cevrimdisi)
    if secenekler.yaz:
        CIKTI.write_text(metin, encoding="utf-8")
        print(f"{CIKTI.relative_to(KOK)} yazıldı: {metin.count(chr(10)) - 8} paket")
        return 0
    mevcut = CIKTI.read_text(encoding="utf-8") if CIKTI.is_file() else ""
    if mevcut != metin:
        print("Bağımlılık envanteri bayat; `python3 scripts/bagimlilik-envanteri.py --yaz` çalıştır.",
              file=sys.stderr)
        return 1
    print("Bağımlılık envanteri Cargo.lock ile güncel.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
