#!/usr/bin/env python3
"""K-496/K-507. P29 için tek bir platform arşivinin giriş ve çıktı sözleşmesi."""
import gzip
import hashlib
import io
from pathlib import Path
import runpy
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

BETIK = Path(__file__).resolve().parents[1] / "p29-arsiv.py"
ARAC = runpy.run_path(str(BETIK))
AC = ARAC["ac"]
SHA = "a" * 40
ETIKET = "v1.0.0-rc.5"
LINUX, MAC, WIN = "linux-x86_64", "macos-arm64", "windows-x86_64"


class P29Arsiv(unittest.TestCase):
    def setUp(self):
        gecici = tempfile.TemporaryDirectory()
        self.addCleanup(gecici.cleanup)
        self.kok = Path(gecici.name)
        self.girdi = self.kok / "indirilen"
        self.girdi.mkdir()
        self.liste = self.girdi / "ZEE-PAKETLERI.sha256"
        self.hedef = self.kok / "yeni"
        self.arsiv = self.girdi / f"zee-{ETIKET}-{LINUX}.tar.gz"
        self.veri = {ad: ad.encode() for ad in ("dil", "dillsp", "SHA256SUMS", "SHA256SUMS.zee-imza",
                                               "sbom.spdx.json", "provenance.intoto.json")}
        self.veri["GIT_SHA"] = (SHA + "\n").encode()
        self.paketle()

    def paketle(self, izin=0o644, atla=None, ek=None):
        with tarfile.open(self.arsiv, "w:gz", format=tarfile.GNU_FORMAT) as tar:
            kok = tarfile.TarInfo("./")
            kok.type = tarfile.DIRTYPE
            tar.addfile(kok)
            for ad, veri in self.veri.items():
                if ad != atla:
                    uye = tarfile.TarInfo("./" + ad)
                    uye.size = len(veri)
                    uye.mode = izin
                    tar.addfile(uye, io.BytesIO(veri))
            if ek:
                tar.addfile(ek, io.BytesIO(b"!"))
        self.ozetle()

    def ozetle(self):
        ozet = hashlib.sha256(self.arsiv.read_bytes()).hexdigest()
        with self.liste.open("wb") as liste:
            for platform in (WIN, LINUX, MAC):
                ad = f"zee-{ETIKET}-{platform}.tar.gz"
                deger = ozet if ad == self.arsiv.name else "0" * 64
                liste.write(f"{deger}  {ad}\n".encode())

    def ret(self, hata, sha=SHA, etiket=ETIKET, platform=LINUX):
        with self.assertRaisesRegex(ValueError, hata):
            AC(self.girdi, etiket, sha, platform, self.hedef)
        self.assertFalse(self.hedef.exists())

    def test_iki_platform_eski_ve_yeni_izinler(self):
        for platform, izin in ((LINUX, 0o644), (MAC, 0o755)):
            with self.subTest(platform=platform):
                if platform == MAC:
                    self.arsiv = self.arsiv.rename(self.girdi / f"zee-{ETIKET}-{MAC}.tar.gz")
                self.paketle(izin)
                hedef = self.kok / platform
                subprocess.run([sys.executable, "-I", "-B", BETIK, self.girdi, ETIKET,
                                SHA, platform, hedef], check=True, capture_output=True)
                self.assertEqual({p.name: p.read_bytes() for p in hedef.iterdir()}, self.veri)
                if sys.platform != "win32":
                    self.assertTrue(all(p.stat().st_mode & 0o111 == 0 for p in hedef.iterdir()))

    def test_kimlik_ve_girdi_kumesi(self):
        self.ret("platform", platform="windows-arm64")
        self.ret("etiket", etiket="../v1.0.0")
        self.ret("kaynak SHA", sha=SHA[:-1])
        self.ret("GIT_SHA", sha="b" * 40)
        self.ret("kümesi", platform=MAC)
        (self.girdi / ".fazla").touch()
        self.ret("kümesi")

    def test_windows_ici_exe_uzantisi_zorunlu(self):
        self.arsiv = self.arsiv.rename(self.girdi / f"zee-{ETIKET}-{WIN}.tar.gz")
        self.ozetle()
        self.ret("yol", platform=WIN)
        for ikili in ("dil", "dillsp"):
            self.veri[ikili + ".exe"] = self.veri.pop(ikili)
        self.paketle()
        AC(self.girdi, ETIKET, SHA, WIN, self.hedef)
        self.assertEqual({p.name: p.read_bytes() for p in self.hedef.iterdir()}, self.veri)

    def test_nihai_arsiv_ozeti_yedi_dosya_ve_izinler_birebir(self):
        AC(self.girdi, ETIKET, SHA, LINUX, self.hedef)
        etiket = "v1.0.0"
        self.arsiv = self.arsiv.rename(self.girdi / f"zee-{etiket}-{LINUX}.tar.gz")
        kume = {"etiket": etiket, "paketler": {LINUX: hashlib.sha256(self.arsiv.read_bytes()).hexdigest()}}

        def denetle():
            ARAC["karsilastir"](self.arsiv, self.hedef, kume, LINUX)

        with self.assertRaisesRegex(ValueError, "0755"):
            denetle()
        self.paketle(0o755)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            denetle()
        kume["paketler"][LINUX] = hashlib.sha256(self.arsiv.read_bytes()).hexdigest()
        denetle()
        for ad, veri in self.veri.items():
            with self.subTest(ad=ad), self.assertRaisesRegex(ValueError, "içeriği"):
                (self.hedef / ad).write_bytes(b"!" + veri[1:])
                denetle()
            (self.hedef / ad).write_bytes(veri)
        (self.hedef / "ek").touch()
        with self.assertRaisesRegex(ValueError, "kümesi"):
            denetle()

    def test_yeniden_acma_yok(self):
        AC(self.girdi, ETIKET, SHA, LINUX, self.hedef)
        (self.hedef / "dil").write_bytes(b"koru")
        with self.assertRaises(FileExistsError):
            AC(self.girdi, ETIKET, SHA, LINUX, self.hedef)
        self.assertEqual((self.hedef / "dil").read_bytes(), b"koru")

    @unittest.skipIf(sys.platform == "win32", "Unix sembolik bağları")
    def test_girdi_ve_hedef_bag_olamaz(self):
        for yol in (self.liste, self.arsiv, self.girdi):
            asil = yol.rename(self.kok / "asil")
            yol.symlink_to(asil)
            self.ret("türü")
            yol.unlink()
            asil.rename(yol)
        self.hedef.symlink_to(self.girdi)
        with self.assertRaises(FileExistsError):
            AC(self.girdi, ETIKET, SHA, LINUX, self.hedef)
        self.assertFalse((self.girdi / "dil").exists())

    def test_uc_kayit_ve_secili_ozet(self):
        tam = self.liste.read_bytes()
        ilk = tam.splitlines(keepends=True)[0]
        for i, veri in enumerate((tam[:-1], tam + ilk, tam[len(ilk):], tam.replace(ilk, ilk.upper()),
                                  tam.replace(b"  zee-", b" *zee-"), tam.replace(b"\n", b"\r\n"),
                                  tam.replace(b"windows", b"linux"), b"!" * 1025)):
            with self.subTest(i=i):
                self.liste.write_bytes(veri)
                self.ret("ZEE-PAKETLERI")
        self.liste.write_bytes(tam)
        self.arsiv.write_bytes(b"degisti")
        self.ret("paket SHA-256")

    def test_eksik_fazla_yinelenen_ve_yol_gecisi(self):
        for ad in self.veri:
            self.paketle(atla=ad)
            self.ret("eksik")
        for ad in ("ek", "dil", "./dil", "././dil", "../dil", "/dil", "alt/dil", "alt\\dil"):
            with self.subTest(ad=ad):
                uye = tarfile.TarInfo(ad)
                uye.size = 1
                self.paketle(ek=uye)
                self.ret("yol")
        self.assertFalse((self.kok / "dil").exists())

    def test_yalniz_duz_dosya(self):
        for tur in (tarfile.REGTYPE, tarfile.SYMTYPE, tarfile.LNKTYPE, tarfile.FIFOTYPE, tarfile.DIRTYPE,
                    tarfile.XHDTYPE, tarfile.GNUTYPE_LONGNAME):
            with self.subTest(tur=tur):
                uye = tarfile.TarInfo("./dil")
                uye.type = tur
                uye.linkname = "dillsp"
                self.paketle(atla="dil", ek=uye)
                self.ret("türü|dizini")

    def test_sinirlar_ve_arsiv_sonu(self):
        paket = self.arsiv.read_bytes()
        with patch.dict(ARAC["paket_oku"].__globals__, SINIR=len(paket) - 1):
            self.ret("paket boyutu")
        with patch.dict(ARAC["paket_oku"].__globals__, SINIR=len(paket)):
            self.ret("gzip")
        for veri in (paket[:-4], paket + paket, paket + gzip.compress(b""), paket + b"\0", paket + b"!"):
            self.arsiv.write_bytes(veri)
            self.ozetle()
            self.ret("gzip")
        self.arsiv.write_bytes(gzip.compress(gzip.decompress(paket) + b"!" * 512))
        self.ozetle()
        self.ret("arşiv sonu")


if __name__ == "__main__":
    unittest.main()
