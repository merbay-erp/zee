#!/usr/bin/env python3
"""K-454: Zee uygulamasını sabit çalışma zamanıyla tekrarlanabilir yerel pakete koyar.

    python3 -I scripts/uygulama-paketi.py --uygulama KLASÖR --artefakt SÜRÜM_KLASÖRÜ \\
        --platform linux|macos|windows --anahtar ED25519_SSH_ANAHTARI --cikti YENİ_KLASÖR

Pakete yalnız `paket-varliklari.txt` içindeki dosyalar ve `SHA256SUMS` ile
doğrulanmış `dil` ikilisi girer. Aynı girdiler aynı arşivi ve aynı imzayı verir.
Kurulum `scripts/uygulama-kur.sh|ps1`, kaldırma `scripts/uygulama-kaldir.sh|ps1`.
"""
import argparse
import gzip
import hashlib
import io
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tarfile
import unicodedata
import zipfile

IMZA_ALANI = "zee-uygulama-paketi"
AZAMI_DOSYA = 64 * 1024 * 1024
AZAMI_ADET = 4096


class Ret(Exception):
    pass


def guvenli_yol(yazim):
    yol = PurePosixPath(yazim)
    parcalar = yazim.split("/")
    if (
        not yazim
        or yol.is_absolute()
        or any(p in ("", ".", "..") or p.endswith((".", " ")) for p in parcalar)
        or any(ord(c) < 32 or c in '\\:*?"<>|' for c in yazim)
        or unicodedata.normalize("NFC", yazim) != yazim
    ):
        raise Ret(f"güvensiz ya da taşınamaz yol: {yazim!r}")
    return yazim


def dosya_oku(kok, goreli, azami=AZAMI_DOSYA):
    yol = kok
    for parca in goreli.split("/"):
        yol = yol / parca
        if yol.is_symlink():
            raise Ret(f"sembolik bağ pakete girmez: {goreli}")
    if not yol.is_file():
        raise Ret(f"bildirilen dosya yok: {goreli}")
    veri = yol.read_bytes()
    if len(veri) > azami:
        raise Ret(f"dosya sınırı aşıldı: {goreli}")
    return veri


def varliklar(uygulama):
    satirlar = dosya_oku(uygulama, "paket-varliklari.txt").decode("utf-8").splitlines()
    yollar = [guvenli_yol(s.strip()) for s in satirlar if s.strip() and not s.startswith("#")]
    if len({y.casefold() for y in yollar}) != len(yollar):
        raise Ret("paket-varliklari.txt içinde yinelenen yol")
    if "proje.dil" not in yollar:
        raise Ret("paket-varliklari.txt proje.dil içermeli")
    return sorted(yollar)


def proje_kimligi(metin):
    def alan(ad):
        bulunan = re.findall(rf'^{ad} "([^"\n]*)" olsun$', metin, re.MULTILINE)
        if len(bulunan) != 1:
            raise Ret(f"proje.dil içinde tek `{ad}` satırı gerekli")
        return bulunan[0]

    ad, surum = alan("proje"), alan("sürüm")
    if not re.fullmatch(r"[a-z][a-z0-9-]{0,62}", ad):
        raise Ret("paket adı küçük ASCII harf, rakam ve - taşımalı")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(-[0-9a-z.-]+)?", surum):
        raise Ret("proje sürümü X.Y.Z olmalı")
    return ad, surum


def calisma_zamani(artefakt, platform):
    ad = "dil.exe" if platform == "windows" else "dil"
    toplamlar = {}
    for satir in dosya_oku(artefakt, "SHA256SUMS").decode("utf-8").splitlines():
        ozet, ayrac, dosya = satir.partition("  ")
        if not ayrac or not re.fullmatch(r"[0-9a-f]{64}", ozet) or dosya in toplamlar:
            raise Ret("SHA256SUMS geçersiz")
        toplamlar[dosya] = ozet
    veri = dosya_oku(artefakt, ad, 512 * 1024 * 1024)
    if toplamlar.get(ad) != hashlib.sha256(veri).hexdigest():
        raise Ret(f"{ad} SHA256SUMS ile eşleşmiyor")
    kimlik = "-"
    if (artefakt / "GIT_SHA").is_file():
        kimlik = dosya_oku(artefakt, "GIT_SHA").decode("ascii").strip()
        if not re.fullmatch(r"[0-9a-f]{40}", kimlik):
            raise Ret("GIT_SHA geçersiz")
    return ad, veri, kimlik


def tar_gz(kok, dosyalar):
    ham = io.BytesIO()
    with tarfile.open(fileobj=ham, mode="w", format=tarfile.PAX_FORMAT) as arsiv:
        for yol, (veri, kip) in dosyalar.items():
            bilgi = tarfile.TarInfo(f"{kok}/{yol}")
            bilgi.size, bilgi.mode, bilgi.mtime = len(veri), kip, 0
            arsiv.addfile(bilgi, io.BytesIO(veri))
    cikti = io.BytesIO()
    with gzip.GzipFile(filename="", fileobj=cikti, mode="wb", compresslevel=9, mtime=0) as sikistirici:
        sikistirici.write(ham.getvalue())
    return cikti.getvalue()


def zip_arsivi(kok, dosyalar):
    cikti = io.BytesIO()
    with zipfile.ZipFile(cikti, "w") as arsiv:
        for yol, (veri, kip) in dosyalar.items():
            bilgi = zipfile.ZipInfo(f"{kok}/{yol}", (1980, 1, 1, 0, 0, 0))
            bilgi.compress_type, bilgi.create_system = zipfile.ZIP_DEFLATED, 3
            bilgi.external_attr = (0o100000 | kip) << 16
            arsiv.writestr(bilgi, veri, compresslevel=9)
    return cikti.getvalue()


def olustur(secenek):
    uygulama, artefakt, cikti = map(Path, (secenek.uygulama, secenek.artefakt, secenek.cikti))
    if cikti.exists():
        raise Ret("çıktı klasörü zaten var; üzerine yazılmaz")
    yollar = varliklar(uygulama)
    if len(yollar) > AZAMI_ADET:
        raise Ret("paket en çok 4096 dosya taşır")
    ad, surum = proje_kimligi(dosya_oku(uygulama, "proje.dil").decode("utf-8"))
    ikili, ikili_verisi, kimlik = calisma_zamani(artefakt, secenek.platform)
    dosyalar = {f"uygulama/{y}": (dosya_oku(uygulama, y), 0o644) for y in yollar}
    dosyalar[f"calisma-zamani/{ikili}"] = (ikili_verisi, 0o755)
    envanter = [
        "# zee-uygulama-paketi-1",
        f"# ad={ad} surum={surum} platform={secenek.platform} zee_git_sha={kimlik}",
        "# yol\tbayt\tsha256",
    ]
    for yol in sorted(dosyalar):
        veri = dosyalar[yol][0]
        envanter.append(f"{yol}\t{len(veri)}\t{hashlib.sha256(veri).hexdigest()}")
    dosyalar["ENVANTER.tsv"] = (("\n".join(envanter) + "\n").encode(), 0o644)
    dosyalar = dict(sorted(dosyalar.items()))
    kok = f"{ad}-{surum}-{secenek.platform}"
    if secenek.platform == "windows":
        arsiv_adi, arsiv = f"{kok}.zip", zip_arsivi(kok, dosyalar)
    else:
        arsiv_adi, arsiv = f"{kok}.tar.gz", tar_gz(kok, dosyalar)
    imza = subprocess.run(
        ["ssh-keygen", "-Y", "sign", "-q", "-f", str(secenek.anahtar), "-n", IMZA_ALANI],
        input=arsiv,
        capture_output=True,
        check=False,
    )
    if imza.returncode != 0 or not imza.stdout.startswith(b"-----BEGIN SSH SIGNATURE-----"):
        raise Ret("ssh-keygen imza üretemedi")
    cikti.mkdir(parents=True)
    (cikti / arsiv_adi).write_bytes(arsiv)
    (cikti / f"{arsiv_adi}.sig").write_bytes(imza.stdout)
    print(f"{arsiv_adi}\t{len(dosyalar)} dosya\tsha256:{hashlib.sha256(arsiv).hexdigest()}")


def main():
    ayristirici = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for ad in ("uygulama", "artefakt", "anahtar", "cikti"):
        ayristirici.add_argument(f"--{ad}", required=True)
    ayristirici.add_argument("--platform", required=True, choices=("linux", "macos", "windows"))
    try:
        olustur(ayristirici.parse_args())
    except (Ret, OSError, UnicodeDecodeError) as hata:
        print(f"RET: {hata}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    for akim in (sys.stdout, sys.stderr):
        akim.reconfigure(encoding="utf-8")
    sys.exit(main())
