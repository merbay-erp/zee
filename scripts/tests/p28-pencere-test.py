#!/usr/bin/env python3
"""K-481. Gerçek Git geçmişi ve salt bellekte bozulan kanıtlar."""

import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch

BETIK = Path(__file__).resolve().parents[1] / "p28-pencere.py"
TANIM = importlib.util.spec_from_file_location("pencere", BETIK)
pencere = importlib.util.module_from_spec(TANIM)
TANIM.loader.exec_module(pencere)
YAN_DAL = "7d15cbb06ad23514f1351cf352b20672d98455c8"


class PencereTesti(unittest.TestCase):
    def test_gercek_tarihce(self):
        sonuc = pencere.denetle()
        self.assertIn("Ana hat 111, dallar dahil 135", sonuc)
        self.assertIn("rc.5 pencere sonrasında değişti", sonuc)

    def test_yan_dalda_eklenip_geri_alinan_kalip(self):
        self.assertNotIn(YAN_DAL, pencere.aralik("--first-parent", pencere.SONRAKI_BIRLESME, 111))
        oku = pencere.belgeler

        def degistir(kimlikler):
            akis = oku(kimlikler)
            for sha in kimlikler:
                yield next(akis)
                yuzey = next(akis)
                if sha == YAN_DAL:
                    yuzey += b"kalip\tgecici\taktif\t0.8.0-dev\tcompiler/src/lsp.rs\t-\n"
                yield yuzey

        with patch.object(pencere, "belgeler", degistir):
            with self.assertRaisesRegex(ValueError, YAN_DAL + " kalıp/koşul/komut"):
                pencere.denetle()

    def test_kapsam_ve_lf(self):
        kayit, yuzey = pencere.belgeler([pencere.SON])
        satirlar = (yuzey + b"api\tkapsam_disi\n").replace(b"\n", b"\r\n")
        pencere.dogrula(pencere.SON, kayit, satirlar, pencere.PENCERE_OZETI)
        for alan in (b"kalip", b"kosul", b"komut"):
            with self.subTest(alan=alan), self.assertRaisesRegex(ValueError, "özeti farklı"):
                degisik = yuzey.replace(alan + b"\t", alan + b"\tbozuk", 1)
                pencere.dogrula(pencere.SON, kayit, degisik, pencere.PENCERE_OZETI)

    def test_tarihi_kisaltmak_veya_rc5_ozetini_kullanmak_gecmez(self):
        kayit, yuzey = pencere.belgeler([pencere.K232])
        erken = kayit.replace(b"2026-11-11", b"2026-11-10")
        with self.assertRaisesRegex(ValueError, "gözlem kaydı farklı"):
            pencere.dogrula(pencere.K232, erken, yuzey, pencere.PENCERE_OZETI)
        kayit, yuzey = pencere.belgeler([pencere.RC5])
        with self.assertRaisesRegex(ValueError, "özeti farklı"):
            pencere.dogrula(pencere.RC5, kayit, yuzey, pencere.PENCERE_OZETI)

    def test_kayip_commit_veya_dosya_gecmez(self):
        git = pencere.git

        def eksilt(*komut, **secenekler):
            cikti = git(*komut, **secenekler)
            if komut[0] != "rev-list":
                return cikti
            return b"".join(s for s in cikti.splitlines(True) if YAN_DAL.encode() not in s)

        with patch.object(pencere, "git", eksilt):
            with self.assertRaisesRegex(ValueError, "gözlem aralığı"):
                pencere.denetle()
        with self.assertRaisesRegex(ValueError, "okunamadı"):
            list(pencere.belgeler(["0" * 40]))


if __name__ == "__main__":
    unittest.main()
