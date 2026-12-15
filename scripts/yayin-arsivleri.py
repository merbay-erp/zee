#!/usr/bin/env python3
"""K-496. Yüklemeden önce üç arşivi imza denetiminden geçmiş girdilerle karşılaştır."""
import hashlib
import io
from pathlib import Path
import re
import sys
import tarfile
import zlib

PLATFORMLAR = ("linux-x86_64", "macos-arm64", "windows-x86_64")
BELGELER = {"GIT_SHA", "SHA256SUMS", "SHA256SUMS.zee-imza", "sbom.spdx.json",
            "provenance.intoto.json"}
LISTE = "ZEE-PAKETLERI.sha256"
BLOK = tarfile.BLOCKSIZE
BOS = bytes(BLOK)
SINIR = 64 * 1024 * 1024


def iste(kosul, hata):
    if not kosul:
        raise ValueError(hata)


def kume(dizin, adlar, klasorler=False):
    iste(not dizin.is_symlink() and dizin.is_dir(), "dizin türü")
    tur = Path.is_dir if klasorler else Path.is_file
    yollar = list(dizin.iterdir())
    iste({yol.name for yol in yollar} == adlar
         and all(not yol.is_symlink() and tur(yol) for yol in yollar), "dosya kümesi veya türü")


def paket_oku(yol, beklenen=None):
    """Yayın ve P29 tek gzip üyesi ile aynı sıkıştırılmış ve açılmış boyut sınırını kullanır."""
    with yol.open("rb") as paket:
        veri = paket.read(SINIR + 1)
    iste(len(veri) <= SINIR, "paket boyutu")
    ozet = hashlib.sha256(veri).hexdigest()
    if beklenen is not None:
        iste(ozet == beklenen, "paket SHA-256")
    gzip = zlib.decompressobj(16 + zlib.MAX_WBITS)
    ham = gzip.decompress(veri, SINIR + 1)
    iste(len(ham) <= SINIR and gzip.eof and not gzip.unused_data, "gzip içeriği veya boyutu")
    return ozet, io.BytesIO(ham)


def karsilastir(akis, uye, yol):
    iste(uye.size == yol.stat().st_size, f"{yol.name} boyutu")
    if yol.name in {"dil", "dillsp"}:
        iste(uye.mode == 0o755, f"{yol.name} Unix çalıştırma izni (0755)")
    with yol.open("rb") as girdi:
        while parca := girdi.read(65536):
            iste(akis.read(len(parca)) == parca, f"{yol.name} içeriği")
    dolgu = -uye.size % BLOK
    iste(akis.read(dolgu) == bytes(dolgu), "dosya dolgusu")


def arsiv(akis, kaynak, dosyalar):
    # GNU tar -C KLASÖR -czf ARŞİV . yalnız kısa adlar ve düz dosyalar üretir.
    # Başlıkları tek tek oku. Uzun ad, PAX ve bağlantı kayıtlarını yorumlama.
    kalan = dosyalar.copy()
    kok = False
    while True:
        blok = akis.read(BLOK)
        if blok == BOS:
            break
        uye = tarfile.TarInfo.frombuf(blok, "utf-8", "strict")
        if uye.type == tarfile.DIRTYPE:
            iste(not kok and uye.name == "." and uye.size == 0, "arşiv dizini")
            kok = True
            continue
        iste(uye.type in (tarfile.REGTYPE, tarfile.AREGTYPE) and not uye.linkname, "arşiv üye türü")
        ad = uye.name.removeprefix("./")
        iste(ad in kalan, "geçersiz yol, fazla veya yinelenen üye")
        kalan.remove(ad)
        karsilastir(akis, uye, kaynak / ad)
    iste(not kalan, "eksik arşiv üyesi")
    # İkinci boş blok ve kayıt dolgusu dışında veri kalmamalı.
    son = akis.read(tarfile.RECORDSIZE + 1)
    iste(len(son) >= BLOK and len(son) % BLOK == 0 and not any(son), "arşiv sonu")


def denetle(indirilen, yayin, sha, etiket):
    iste(re.fullmatch(r"[0-9a-f]{40}", sha), "kaynak SHA")
    iste(re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?", etiket), "etiket")
    adlar = {ad: f"zee-{etiket}-{ad}.tar.gz" for ad in PLATFORMLAR}
    kume(indirilen, {f"surum-{sha}-{ad}" for ad in adlar}, klasorler=True)
    kume(yayin, set(adlar.values()) | {LISTE})
    satirlar = []
    for ad, dosya in adlar.items():
        kaynak = indirilen / f"surum-{sha}-{ad}"
        ek = ".exe" if ad == "windows-x86_64" else ""
        dosyalar = BELGELER | {"dil" + ek, "dillsp" + ek}
        kume(kaynak, dosyalar)
        iste((kaynak / "GIT_SHA").read_bytes() == (sha + "\n").encode(), "GIT_SHA")
        ozet, akis = paket_oku(yayin / dosya)
        satirlar.append(f"{ozet}  {dosya}\n".encode("ascii"))
        with akis:
            arsiv(akis, kaynak, dosyalar)
    with (yayin / LISTE).open("rb") as liste:
        veri = liste.read(sum(map(len, satirlar)) + 1)
    iste(sorted(veri.splitlines(keepends=True)) == sorted(satirlar), LISTE)


if __name__ == "__main__":
    try:
        iste(len(sys.argv) == 5, "kullanım: yayin-arsivleri.py İNDİRİLEN YAYIN SHA ETİKET")
        denetle(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4])
    except (OSError, ValueError, tarfile.TarError, zlib.error) as exc:
        sys.exit(f"Yayın arşivleri reddedildi ({exc})")
    print("Üç yayın arşivi, platform başına yedi dosya ve SHA-256 listesi eşleşti.")
