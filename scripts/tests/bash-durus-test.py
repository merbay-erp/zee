#!/usr/bin/env python3
"""K-509. Gerçek denetim satırları, Bash'in otomatik durmasına gerek duymamalı."""
from pathlib import Path
import subprocess
import tempfile
import unittest

DEPO = Path(__file__).resolve().parents[2]
ARAC = DEPO / "scripts/tests/rust-arac-zinciri-test.sh"
TATBIKAT = DEPO / ".github/workflows/kurulum-tatbikati.yml"


class BashDurusTesti(unittest.TestCase):
    def denetle(self, yol, vakalar, baslangic=""):
        # Araç testinin başında heredoc ile üretilen maket komutları dışarıda tut.
        kaynak = yol.read_text(encoding="utf-8")
        if baslangic:
            self.assertIn(baslangic, kaynak)
            kaynak = kaynak.split(baslangic, 1)[1]
        satirlar = [s.strip() for s in kaynak.splitlines() if s.lstrip().startswith("[[ ")]
        self.assertEqual(len(satirlar), len(vakalar))
        for sira, (satir, (olumlu, olumsuz)) in enumerate(zip(satirlar, vakalar), 1):
            # Gerçek kipin yanında, yeni Bash sürümlerinde de açık çıkışı sınamak için +e.
            for kip in ("-e", "+e"):
                for girdi, kod in [(olumlu, 0), (olumsuz, 1)]:
                    with self.subTest(dosya=yol.name, sira=sira, satir=satir, kip=kip, kod=kod):
                        self.sinama(satir, girdi, kip, kod)

    def sinama(self, satir, girdi, kip, kod):
        betik = f"""set -euo pipefail
gecici=$PWD
ZEE_TEST_KOMUTLAR=$PWD/komutlar
uname() {{ echo "$MIMARI"; }}
sw_vers() {{ echo "$SURUM"; }}
{girdi}
echo hazir
set {kip}
{satir}
echo sonraki_adim
"""
        with tempfile.TemporaryDirectory(prefix="zee bash ") as kok:
            sonuc = subprocess.run(
                ["/bin/bash", "--noprofile", "--norc", "-c", betik],
                cwd=kok, env={"PATH": "/usr/bin:/bin"}, text=True,
                capture_output=True, timeout=5,
            )
        self.assertEqual(sonuc.stderr, "")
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
        ])


if __name__ == "__main__":
    unittest.main()
