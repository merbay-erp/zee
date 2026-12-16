#!/usr/bin/env python3
"""K-507. İmzası denetlenen nihai paketi aynı çalışmanın P29 sistem raporuyla eşle.

Cihazda Ed25519 doğrulamasını p29-cihaz.py, yayın işinde imza-dogrula.sh yapar.
Bu denetim kararlı sürüm için gereklidir. Sahip onayı ayrıca alınır.
"""
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import runpy

SCRIPTS = Path(__file__).resolve().parent
ARSIV = runpy.run_path(str(SCRIPTS / "p29-arsiv.py"))
LSP = runpy.run_path(str(SCRIPTS / "calisma-ortami-denetle.py"))
iste = ARSIV["iste"]
UNIX_PATH = "/usr/bin:/bin:/usr/sbin:/sbin"
WINDOWS_PATH = r"%SystemRoot%\System32;%SystemRoot%"
HEDEFLER = {
    "linux-x86_64": ("ubuntu-24-04", "x86_64-unknown-linux-gnu",
                     r"Ubuntu 24\.04 / Linux [0-9]+\.[0-9]+\.[0-9]+(?:-[0-9]+)? / glibc 2\.39"),
    "macos-arm64": ("macos-15", "aarch64-apple-darwin", r"15\.[0-9]+(?:\.[0-9]+)?"),
    "windows-x86_64": ("windows-10-22h2", "x86_64-pc-windows-msvc", r"10\.0\.19045\.(0|[1-9][0-9]{0,9})"),
}


def ozet(veri):
    return hashlib.sha256(veri).hexdigest()


def belge(veri):
    return json.loads(veri.decode("utf-8"), object_pairs_hook=LSP["tekil_nesne"])


def kume_dogrula(kume):
    kaliplar = {"sha": "[0-9a-f]{40}", "tree": "[0-9a-f]{40}", "rc_sha256": "[0-9a-f]{64}",
                "run_id": "[1-9][0-9]*", "run_attempt": "[1-9][0-9]*",
                "etiket": r"v[0-9]+\.[0-9]+\.[0-9]+"}
    iste(type(kume) is dict and set(kume) == set(kaliplar) | {"sema", "paketler"}
         and kume["sema"] == "zee-yayin-kumesi-1", "P29 yayın kümesi")
    for ad, kalip in kaliplar.items():
        iste(type(kume[ad]) is str and re.fullmatch(kalip, kume[ad]), f"P29 yayın kümesi {ad}")
    paketler = kume["paketler"]
    iste(type(paketler) is dict and paketler.keys() == HEDEFLER.keys()
         and all(type(h) is str and re.fullmatch("[0-9a-f]{64}", h) for h in paketler.values())
         and len(set(paketler.values())) == 3, "P29 üç platformun paket özetleri")


def kume_oku(yol, arsiv, paket, sha, profil):
    iste(yol.is_file() and not yol.is_symlink(), "P29 küme dosyası")
    with yol.open("rb") as dosya:
        veri = dosya.read(4097)
    iste(len(veri) <= 4096, "P29 küme boyutu")
    kume = belge(veri)
    kume_dogrula(kume)
    platform = next((ad for ad, alanlar in HEDEFLER.items() if alanlar[0] == profil), None)
    iste(platform and kume["sha"] == sha, "P29 profil veya bağımsız kaynak SHA")
    ARSIV["karsilastir"](arsiv, paket, kume, platform)
    return kume, platform


def imza_bilgisi(veri, toplam):
    anahtar = SCRIPTS.parent / "docs/yayinci-anahtari-v1.txt"
    key = dict(line.split() for line in anahtar.read_text(encoding="utf-8").splitlines()
               if line and not line.startswith("#"))
    sig = belge(veri)
    iste(sig["sema"] == "zee-surum-imza-v1" and sig["dosya"] == "SHA256SUMS"
         and sig["acik_anahtar"] == key["acik"] and sig["anahtar_kimligi"] == key["kimlik"]
         and sig["sha256"] == ozet(toplam) and re.fullmatch("[0-9a-f]{128}", sig["ed25519"]),
         "İmza, özet veya yayıncı anahtarı uyuşmuyor")
    return key, sig


def paket_bagi(paket, kume, platform):
    return {"arsiv_sha256": kume["paketler"][platform],
            "imza_sha256": ozet((paket / "SHA256SUMS.zee-imza").read_bytes()),
            "sbom_sha256": ozet((paket / "sbom.spdx.json").read_bytes())}


def paket_kaydi(paket, kume, platform):
    """Özetleri rapordan bağımsız olarak, doğrulanmış paketin yedi dosyasından al."""
    adlar = ARSIV["dosya_adlari"](platform)
    ARSIV["YAYIN"]["kume"](paket, adlar)
    sha = kume["sha"]
    surum = kume["etiket"][1:]
    iste((paket / "GIT_SHA").read_bytes() == (sha + "\n").encode(), "P29 GIT_SHA")
    ikililer = {ad: ozet((paket / ad).read_bytes()) for ad in ARSIV["ikili_adlari"](platform)}
    toplam = (paket / "SHA256SUMS").read_bytes()
    iste(toplam == "".join(f"{h}  {ad}\n" for ad, h in ikililer.items()).encode(), "P29 SHA256SUMS")
    key, _ = imza_bilgisi((paket / "SHA256SUMS.zee-imza").read_bytes(), toplam)
    ham = (paket / "provenance.intoto.json").read_bytes()
    args = belge(ham)["predicate"]["buildDefinition"]["externalParameters"]
    iste(args["gitCommit"] == sha and args["surum"] == surum
         and args["platform"] == HEDEFLER[platform][1], "P29 provenance kimliği")
    epoch = args["sourceDateEpoch"]
    iste(type(epoch) is int and epoch >= 0, "P29 kaynak zamanı")
    return {"git_sha": sha, "sha256": ikililer, "yayinci": key["kimlik"], "sha256sums": ozet(toplam),
            "provenance_sha256": ozet(ham), "surum": surum, **paket_bagi(paket, kume, platform)}, epoch


def sistem_dogrula(rapor, platform):
    profil, hedef, kalip = HEDEFLER[platform]
    win = platform == "windows-x86_64"
    alanlar = {"sema", "platform", "os", "path", "utc", "durum", "kume", "paket", "derleme", "cikis",
               "fiziksel_cihaz_kaniti", "baslangic_ev_ve_gecici_dizin_bos", "rust_ve_brew_path",
               "program", "didOpen", "lsp_cli_ayni_derleme", "kaldirma_sonrasi_ikili_ve_manifest_yok"}
    if win:
        alanlar.update({"display_version", "kaynak_salt_okunur", "kurulu_salt_okunur_degil"})
    iste(type(rapor) is dict and set(rapor) == alanlar, "P29 sistem raporu alanları")
    es = re.fullmatch(kalip, rapor["os"])
    iste(es and rapor["sema"] == f"zee-p29-{profil}-v1" and rapor["platform"] == hedef
         and rapor["fiziksel_cihaz_kaniti"] is False
         and rapor["durum"] == "sahip-incelemesi-gerekli", "P29 sistem veya inceleme durumu")
    if win:
        iste(int(es[1]) <= 0xffffffff and rapor["display_version"] == "22H2"
             and rapor["kaynak_salt_okunur"] is True and rapor["kurulu_salt_okunur_degil"] is True,
             "P29 Windows sürümü veya salt okunur ortam")
    iste(rapor["path"] == (WINDOWS_PATH if win else UNIX_PATH)
         and rapor["baslangic_ev_ve_gecici_dizin_bos"] is True and rapor["rust_ve_brew_path"] is False
         and rapor["kaldirma_sonrasi_ikili_ve_manifest_yok"] is True, "P29 temiz ortam veya kaldırma")
    iste(rapor["program"] == "Dünyaya merhaba\n" and rapor["didOpen"] == "A001"
         and rapor["lsp_cli_ayni_derleme"] is True, "P29 program ve LSP")
    cikis = rapor["cikis"]
    iste(type(cikis) is dict and set(cikis) == {"imza", "kur", "surum", "program", "dillsp", "kaldir"}
         and all(type(kod) is int and kod == 0 for kod in cikis.values()), "P29 işlem çıkışları")


def denetle(rapor, kume, platform, paket):
    """Yalnız verilen platformun nihai sistem kaydını doğrular. Yayın izni vermez."""
    try:
        kume_dogrula(kume)
        sistem_dogrula(rapor, platform)
        iste(rapor["kume"] == kume, "P29 kaynak, etiket, çalışma veya paket kümesi farklı")
        kayit, epoch = paket_kaydi(paket, kume, platform)
        iste(rapor["paket"] == kayit, "P29 paket veya imza kaydı farklı")
        zaman = datetime.fromisoformat(rapor["utc"])
        iste(zaman.tzinfo == timezone.utc and zaman.isoformat(timespec="seconds") == rapor["utc"]
             and zaman.timestamp() >= epoch, "P29 rapor zamanı")
        tarih = datetime.fromtimestamp(epoch, timezone.utc).date().isoformat()
        kimlik = rapor["derleme"]
        iste(kimlik == {"schema": "zee-build-v1", "version": kayit["surum"], "source_sha": kume["sha"],
                        "source_date": tarih, "channel": "stable", "dirty": False}
             and kimlik["dirty"] is False, "P29 kararlı derleme kimliği")
    except (KeyError, TypeError, AttributeError, IndexError, OverflowError, OSError, RecursionError) as exc:
        raise ValueError("P29 paket veya rapor biçimi geçersiz") from exc


if __name__ == "__main__":
    raise SystemExit("P29 denetimi yalnız cihaz ve yayın araçları tarafından çağrılır.")
