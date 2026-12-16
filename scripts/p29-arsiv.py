#!/usr/bin/env python3
"""K-496/K-507. P29 imza denetimi için tek bir platform paketini veri olarak aç."""
from pathlib import Path
import re
import runpy
import sys
import tarfile
import zlib

YAYIN = runpy.run_path(str(Path(__file__).with_name("yayin-arsivleri.py")))
iste = YAYIN["iste"]
LISTE = YAYIN["LISTE"]
BLOK = tarfile.BLOCKSIZE
paket_oku = YAYIN["paket_oku"]


def ikili_adlari(platform):
    iste(platform in YAYIN["PLATFORMLAR"], "platform")
    ek = ".exe" if platform == "windows-x86_64" else ""
    return ("dil" + ek, "dillsp" + ek)


def dosya_adlari(platform):
    return YAYIN["BELGELER"] | set(ikili_adlari(platform))


def karsilastir(arsiv, paket, kume, platform):
    """Nihai paket için yedi dosyanın baytları ve Unix arşiv izinleri de eşleşir."""
    adlar = dosya_adlari(platform)
    YAYIN["kume"](paket, adlar)
    iste(not arsiv.is_symlink() and arsiv.is_file()
         and arsiv.name == f"zee-{kume['etiket']}-{platform}.tar.gz", "P29 yayın arşivi")
    try:
        _, akis = paket_oku(arsiv, kume["paketler"][platform])
        with akis:
            YAYIN["arsiv"](akis, paket, adlar)
    except (tarfile.TarError, zlib.error) as exc:
        raise ValueError("P29 arşivi okunamadı") from exc


def oku(indirilen, etiket, platform):
    iste(platform in YAYIN["PLATFORMLAR"], "platform")
    iste(re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?", etiket), "etiket")
    adlar = {p: f"zee-{etiket}-{p}.tar.gz" for p in YAYIN["PLATFORMLAR"]}
    ad = adlar[platform]
    YAYIN["kume"](indirilen, {LISTE, ad})
    with (indirilen / LISTE).open("rb") as liste:
        veri = liste.read(1025)
    iste(len(veri) <= 1024, LISTE)
    ozetler = {}
    for satir in veri.decode("ascii").splitlines(keepends=True):
        es = re.fullmatch(r"([0-9a-f]{64})  (.+)\n", satir)
        iste(es and es[2] in adlar.values() and es[2] not in ozetler, LISTE)
        ozetler[es[2]] = es[1]
    iste(len(ozetler) == len(adlar), LISTE)
    _, akis = paket_oku(indirilen / ad, ozetler[ad])
    return akis


def ac(indirilen, etiket, sha, platform, hedef):
    iste(re.fullmatch(r"[0-9a-f]{40}", sha), "kaynak SHA")
    beklenen = dosya_adlari(platform)
    akis = oku(indirilen, etiket, platform)
    dosyalar = {}
    kok = False
    # Yalnız kısa dosya adları. PAX, uzun ad veya bağlantı kayıtları işlenmez.
    while (blok := akis.read(BLOK)) != bytes(BLOK):
        uye = tarfile.TarInfo.frombuf(blok, "utf-8", "strict")
        if uye.type == tarfile.DIRTYPE:
            iste(not kok and uye.name == "." and uye.size == 0, "arşiv dizini")
            kok = True
            continue
        iste(uye.type in (tarfile.REGTYPE, tarfile.AREGTYPE) and not uye.linkname, "üye türü")
        ad = uye.name.removeprefix("./")
        iste(ad in beklenen and ad not in dosyalar, "geçersiz yol veya yinelenen üye")
        iste(0 < uye.size <= YAYIN["SINIR"], "üye boyutu")
        dosyalar[ad] = akis.read(uye.size)
        dolgu = -uye.size % BLOK
        iste(len(dosyalar[ad]) == uye.size and akis.read(dolgu) == bytes(dolgu), "üye verisi")
    son = akis.read()
    iste(BLOK <= len(son) <= tarfile.RECORDSIZE and len(son) % BLOK == 0 and not any(son),
         "arşiv sonu")
    iste(dosyalar.keys() == beklenen, "eksik arşiv üyesi")
    iste(dosyalar["GIT_SHA"] == (sha + "\n").encode("ascii"), "GIT_SHA")
    # rc.5 ikilileri 0644 olabilir. İzinleri imza denetiminden sonra kur.sh verir.
    hedef.mkdir(mode=0o700)
    for ad in beklenen:
        with (hedef / ad).open("xb") as cikti:
            cikti.write(dosyalar[ad])


if __name__ == "__main__":
    try:
        iste(len(sys.argv) == 6, "kullanım: p29-arsiv.py İNDİRİLEN ETİKET SHA PLATFORM YENİ-KLASÖR")
        ac(Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4], Path(sys.argv[5]))
    except (OSError, ValueError, tarfile.TarError, zlib.error) as exc:
        sys.exit(f"P29 arşivi reddedildi ({exc})")
    print("Arşiv özeti ve GIT_SHA eşleşti. Yedi dosya imza denetimine hazır.")
