#!/usr/bin/env python3
"""K-509. Gerçek koşulları hem tek başına hem tatbikatın kendi akışında denetle."""
from pathlib import Path
import subprocess
import tempfile
import textwrap
import unittest

DEPO = Path(__file__).resolve().parents[2]
ARAC = DEPO / "scripts/tests/rust-arac-zinciri-test.sh"
TATBIKAT = DEPO / ".github/workflows/kurulum-tatbikati.yml"
ETIKET_HATASI = "Geçersiz sürüm etiketi."
SHA_HATASI = "Kaynak SHA 40 küçük onaltılık karakterden oluşmalı."
UBUNTU_HATASI = "Tatbikat için Ubuntu 24.04 x86_64 gerekli."
MACOS_HATASI = "Tatbikat için macOS 15 arm64 gerekli."


def kosullar(kaynak):
    """Tek satırlık denetimi veya kendi girintisinde kapanan hata bloğunu al."""
    satirlar = iter(kaynak.splitlines())
    for satir in satirlar:
        if not satir.lstrip().startswith("[[ "):
            continue
        blok = [satir]
        if satir.endswith("|| {"):
            kapanis = satir.split("[[", 1)[0] + "}"
            for devam in satirlar:
                blok.append(devam)
                if devam == kapanis:
                    break
            else:
                raise ValueError(f"Kapanmamış hata bloğu: {satir}")
        yield textwrap.dedent("\n".join(blok))


class BashDurusTesti(unittest.TestCase):
    def denetle(self, yol, vakalar, baslangic="", tanilar=None):
        # Araç testinin başında heredoc ile üretilen maket komutları dışarıda tut.
        kaynak = yol.read_text(encoding="utf-8")
        if baslangic:
            self.assertIn(baslangic, kaynak)
            kaynak = kaynak.split(baslangic, 1)[1]
        bloklar = list(kosullar(kaynak))
        self.assertEqual(len(bloklar), len(vakalar))
        if tanilar is not None:
            self.assertEqual(len(tanilar), len(vakalar))
        for sira, (blok, (olumlu, olumsuz)) in enumerate(zip(bloklar, vakalar), 1):
            # Gerçek kipin yanında, yeni Bash sürümlerinde de açık çıkışı sınamak için +e.
            for kip in ("-e", "+e"):
                for girdi, kod in [(olumlu, 0), (olumsuz, 1)]:
                    with self.subTest(dosya=yol.name, sira=sira, kip=kip, kod=kod):
                        hata = tanilar[sira - 1] + "\n" if kod and tanilar else ""
                        self.sinama(blok, girdi, kip, kod, hata)

    def sinama(self, blok, girdi, kip, kod, hata):
        betik = f"""set -euo pipefail
gecici=$PWD
ZEE_TEST_KOMUTLAR=$PWD/komutlar
uname() {{ echo "$MIMARI"; }}
sw_vers() {{ echo "$SURUM"; }}
{girdi}
echo hazir
set {kip}
{blok}
echo sonraki_adim
"""
        with tempfile.TemporaryDirectory(prefix="zee bash ") as kok:
            sonuc = subprocess.run(
                ["/bin/bash", "--noprofile", "--norc", "-c", betik],
                cwd=kok, env={"PATH": "/usr/bin:/bin"}, text=True,
                capture_output=True, timeout=5,
            )
        self.assertEqual(sonuc.stderr, hata)
        self.assertEqual(sonuc.stdout, "hazir\nsonraki_adim\n" if kod == 0 else "hazir\n")
        self.assertEqual(sonuc.returncode, kod)

    def test_arac_zinciri(self):
        alti = ("printf 'a\\n%.0s' {1..6} > komutlar", "printf 'a\\n%.0s' {1..5} > komutlar")
        ikililer = "mkdir -p depo/goreli-windows && touch depo/goreli-windows/dil.exe"
        tani = "mkdir -p tani/a tani/b && touch tani/a/dil tani/b/dil"
        rustc = "RUSTC=rustc ZEE_TEST_RUSTC_PATH=rustc RUSTC_WORKSPACE_WRAPPER="
        self.denetle(ARAC, [
            ("RUSTUP_TOOLCHAIN=1.93.1", "RUSTUP_TOOLCHAIN=9.9.9"),
            (rustc + " RUSTC_WRAPPER=", rustc + " RUSTC_WRAPPER=eski"),
            alti,
            (ikililer + " && touch depo/goreli-windows/dillsp.exe", ikililer),
            alti,
            (":", "mkdir ret-surum"),
            (tani + " && touch tani/DURUM", tani),
            ("kip=kirli", "kip=kirli && mkdir ret-kirli"),
            (":", "mkdir ret-mutasyon"),
            (":", "mkdir ret-head"),
            ("printf 'a\\n%.0s' {1..4} > komutlar", "printf 'a\\n%.0s' {1..3} > komutlar"),
        ], 'source "$depo_koku/scripts/rust-arac-zinciri.sh"')

    def test_kurulum_tatbikati(self):
        self.denetle(TATBIKAT, [
            ("ETIKET=v1.0.0-rc.5", "ETIKET=v1.0.0-beta"),
            ("KAYNAK=" + "a" * 40, "KAYNAK=" + "a" * 39),
            ("ID=ubuntu VERSION_ID=24.04 MIMARI=x86_64", "ID=ubuntu VERSION_ID=26.04 MIMARI=x86_64"),
            ("ZEE_HEDEF=macos-15 SURUM=15.7 MIMARI=arm64", "ZEE_HEDEF=macos-15 SURUM=15.7 MIMARI=x86_64"),
        ], tanilar=[ETIKET_HATASI, SHA_HATASI, UBUNTU_HATASI, MACOS_HATASI])


def on_kontrol(sonraki):
    """İlk API çağrısından veya kurulumdan önceki gerçek run bloğunu al."""
    once, _ = TATBIKAT.read_text(encoding="utf-8").split("\n          " + sonraki)
    _, betik = once.rsplit("\n        run: |\n", 1)
    ayar, govde = textwrap.dedent(betik).split("\n", 1)
    if ayar != "set -euo pipefail":
        raise ValueError("Tatbikatın Bash ayarları değişti")
    return govde


class KurulumTatbikati(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.kaynak = on_kontrol('test "$(gh api ')
        sistem = on_kontrol('paket="$RUNNER_TEMP/girdi/surum"\n          bash scripts/kur.sh')
        # Ana makineyi sorgulama. Gerçek if/else kollarına sabit sistem verilerini ver.
        once, sonra = sistem.split(". /etc/os-release")
        cls.sistem = once + ":" + sonra

    def denetle(self, govde, ortam, hata=None):
        for kip in ("-e", "+e"):
            with self.subTest(kip=kip, ortam=ortam):
                betik = f"""set -euo pipefail
uname() {{ echo "$MIMARI"; }}
sw_vers() {{ echo "$SURUM"; }}
set {kip}
{govde}
echo devam
"""
                sonuc = subprocess.run(
                    ["/bin/bash", "--noprofile", "--norc", "-c", betik],
                    env={"PATH": "/dev/null", **ortam}, capture_output=True, text=True, timeout=5,
                )
                beklenen = (1, "", hata + "\n") if hata else (0, "devam\n", "")
                self.assertEqual((sonuc.returncode, sonuc.stdout, sonuc.stderr), beklenen)

    def test_kararli_ve_rc_etiketi(self):
        for etiket in ["v1.0.0", "v1.0.0-rc.5"]:
            self.denetle(self.kaynak, {"ETIKET": etiket, "KAYNAK": "a1" * 20})

    def test_gecersiz_etiket(self):
        for etiket in ["", "1.0.0", "v1.0.0-beta.1", "v1.0.0-rc.", "v1.0.0-rc.1x"]:
            self.denetle(self.kaynak, {"ETIKET": etiket, "KAYNAK": "a1" * 20}, ETIKET_HATASI)

    def test_gecersiz_sha(self):
        for sha in ["", "a" * 39, "a" * 41, "A" * 40, "g" * 40]:
            self.denetle(self.kaynak, {"ETIKET": "v1.0.0", "KAYNAK": sha}, SHA_HATASI)

    def test_ubuntu(self):
        ortam = dict(ZEE_HEDEF="ubuntu-24.04", ID="ubuntu", VERSION_ID="24.04", MIMARI="x86_64")
        self.denetle(self.sistem, ortam)
        for fark in [dict(ID="debian"), dict(VERSION_ID="22.04"), dict(MIMARI="arm64")]:
            self.denetle(self.sistem, {**ortam, **fark}, UBUNTU_HATASI)

    def test_macos(self):
        ortam = dict(ZEE_HEDEF="macos-15", SURUM="15.7.4", MIMARI="arm64")
        self.denetle(self.sistem, ortam)
        for fark in [dict(ZEE_HEDEF="macos-14"), dict(SURUM="14.7"), dict(MIMARI="x86_64")]:
            self.denetle(self.sistem, {**ortam, **fark}, MACOS_HATASI)


if __name__ == "__main__":
    unittest.main()
