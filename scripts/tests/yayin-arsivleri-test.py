#!/usr/bin/env python3
"""K-496. Sentetik paketlerden son yayın dosyalarına kadar arşiv sözleşmesi."""
import gzip
import hashlib
import io
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

BETIK = Path(__file__).resolve().parents[1] / "yayin-arsivleri.py"
ARAC = runpy.run_path(str(BETIK))
SHA = "a" * 40
ETIKET = "v1.0.0-rc.5"
LINUX = "linux-x86_64"
MAC = "macos-arm64"
WIN = "windows-x86_64"


class Arsivler(unittest.TestCase):
    def setUp(self):
        gecici = tempfile.TemporaryDirectory()
        self.addCleanup(gecici.cleanup)
        self.kok = Path(gecici.name)
        self.girdi = self.kok / "indirilen"
        self.yayin = self.kok / "yayın"
        self.yayin.mkdir()
        self.liste = self.yayin / "ZEE-PAKETLERI.sha256"
        for ad in (LINUX, MAC, WIN):
            dizin = self.dizin(ad)
            dizin.mkdir(parents=True)
            ek = ".exe" if ad == WIN else ""
            for dosya in ("dil" + ek, "dillsp" + ek, "SHA256SUMS", "SHA256SUMS.zee-imza",
                          "sbom.spdx.json", "provenance.intoto.json"):
                (dizin / dosya).write_bytes((ad + dosya).encode() + b"\0" * 512)
            (dizin / "GIT_SHA").write_bytes((SHA + "\n").encode())
            self.paketle(ad)
        self.toplamlar()

    def dizin(self, ad):
        return self.girdi / f"surum-{SHA}-{ad}"

    def yol(self, ad):
        return self.yayin / f"zee-{ETIKET}-{ad}.tar.gz"

    def paketle(self, ad, atla=None, ek=()):
        with tarfile.open(self.yol(ad), "w:gz", format=tarfile.GNU_FORMAT) as tar:
            kok = tarfile.TarInfo("./")
            kok.type = tarfile.DIRTYPE
            tar.addfile(kok)
            for p in sorted(self.dizin(ad).iterdir(), reverse=True):
                if p.name == atla:
                    continue
                uye = tarfile.TarInfo("./" + p.name)
                uye.mode = 0o755 if p.name in ("dil", "dillsp") else 0o644
                uye.size = p.stat().st_size
                with p.open("rb") as f:
                    tar.addfile(uye, f)
            for uye, veri in ek:
                uye.size = len(veri)
                tar.addfile(uye, io.BytesIO(veri))

    def toplamlar(self):
        yollar = sorted(self.yayin.glob("*.tar.gz"), reverse=True)
        self.liste.write_bytes(b"".join(
            f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n".encode() for p in yollar
        ))

    def denetle(self, etiket=ETIKET, sha=SHA):
        ARAC["denetle"](self.girdi, self.yayin, sha, etiket)

    def ret(self, hata):
        # Her bozulan arşiv için dış özetler doğru kalsa da içerik reddedilmeli.
        self.toplamlar()
        with self.assertRaisesRegex(ValueError, hata):
            self.denetle()

    def test_sirasiz_uyeler_ve_ozetler_kararli_ve_aday(self):
        self.denetle()
        for ad in (LINUX, MAC, WIN):
            self.yol(ad).rename(self.yayin / f"zee-v1.0.0-{ad}.tar.gz")
        self.toplamlar()
        self.denetle("v1.0.0")

    def test_kaynak_ve_etiket(self):
        for sha, etiket in (("a" * 39, ETIKET), (SHA, "../v1.0.0"), (SHA, "v1.0.0-rc.4")):
            with self.subTest(sha=sha, etiket=etiket), self.assertRaises(ValueError):
                self.denetle(etiket, sha)
        (self.dizin(WIN) / "GIT_SHA").write_bytes(b"b" * 40 + b"\n")
        self.paketle(WIN)
        self.ret("GIT_SHA")

    def test_eksik_fazla_yanlis_ad(self):
        fazla = self.yayin / ".fazla"
        fazla.touch()
        self.ret("küme")
        fazla.unlink()
        self.yol(MAC).rename(self.yayin / "yanlis.tar.gz")
        self.ret("küme")
        (self.yayin / "yanlis.tar.gz").unlink()
        self.ret("küme")

    def test_girdide_eksik_ve_fazla_belge(self):
        (self.dizin(LINUX) / "fazla").touch()
        self.ret("küme")
        (self.dizin(LINUX) / "fazla").unlink()
        (self.dizin(MAC) / "SHA256SUMS.zee-imza").unlink()
        self.ret("küme")

    def test_ozet_listesi_tam_eslesmeli(self):
        tam = self.liste.read_bytes()
        ilk = tam.splitlines(keepends=True)[0]
        for i, veri in enumerate((tam[:-1], tam + ilk, tam.replace(ilk, b""),
                                  tam.replace(b"  zee-", b" *zee-"), b"!" + tam[1:],
                                  tam.replace(b"  zee-", b"  ../zee-"))):
            self.liste.write_bytes(veri)
            with self.subTest(i=i), self.assertRaisesRegex(ValueError, "ZEE-PAKETLERI"):
                self.denetle()

    def test_eksik_fazla_yinelenen_ve_yanlis_yollar(self):
        self.paketle(WIN, atla="dillsp.exe")
        self.ret("eksik")
        for ad in ("./.ek", "./dil.exe", "dil.exe", "../dil.exe", "/dil.exe",
                   "././dil.exe", "alt/dil.exe", "alt\\dil.exe"):
            with self.subTest(ad=ad):
                atla = None if ad in ("./.ek", "./dil.exe", "dil.exe") else "dil.exe"
                veri = (self.dizin(WIN) / "dil.exe").read_bytes()
                self.paketle(WIN, atla=atla, ek=[(tarfile.TarInfo(ad), veri)])
                self.ret("yol")

    @unittest.skipIf(sys.platform == "win32", "Unix yayın işindeki sembolik bağlar")
    def test_dosyalar_bag_olamaz(self):
        for p in (self.liste, self.yol(LINUX), self.dizin(WIN) / "GIT_SHA"):
            with self.subTest(ad=p.name):
                asil = p.rename(self.kok / "asil")
                p.symlink_to(asil)
                with self.assertRaisesRegex(ValueError, "türü"):
                    self.denetle()
                p.unlink()
                asil.rename(p)

    def test_tur_ve_bag_reddi(self):
        for tur in (tarfile.REGTYPE, tarfile.SYMTYPE, tarfile.LNKTYPE, tarfile.FIFOTYPE, tarfile.DIRTYPE,
                    tarfile.GNUTYPE_LONGNAME, tarfile.XHDTYPE):
            with self.subTest(tur=tur):
                uye = tarfile.TarInfo("./GIT_SHA")
                uye.type = tur
                uye.linkname = "dil"
                self.paketle(LINUX, atla="GIT_SHA", ek=[(uye, b"")])
                self.ret("türü|dizini")

    def test_bayt_degistirme_ve_kisaltma(self):
        for p in self.dizin(MAC).iterdir():
            with self.subTest(dosya=p.name):
                uye = tarfile.TarInfo("./" + p.name)
                uye.mode = 0o755
                self.paketle(MAC, atla=p.name, ek=[(uye, b"!" + p.read_bytes()[1:])])
                self.ret("içeriği")
                self.paketle(MAC, atla=p.name, ek=[(uye, p.read_bytes()[:-1])])
                self.ret("boyutu")

    def test_unix_ikisi_de_calistirilabilir_olmali(self):
        for ad in (LINUX, MAC):
            for adim in ("dil", "dillsp"):
                with self.subTest(platform=ad, dosya=adim):
                    uye = tarfile.TarInfo("./" + adim)
                    uye.mode = 0o644
                    self.paketle(ad, atla=adim, ek=[(uye, (self.dizin(ad) / adim).read_bytes())])
                    self.ret("0755")
            self.paketle(ad)

    def test_tar_sonu_ve_gzip_butunlugu(self):
        yol = self.yol(LINUX)
        tam = yol.read_bytes()
        ham = gzip.decompress(tam)
        yol.write_bytes(gzip.compress(ham + ham))
        self.ret("arşiv sonu")
        for veri in (tam[:-4], tam + tam, tam + gzip.compress(b""), tam + b"\0"):
            yol.write_bytes(veri)
            self.ret("gzip")
        yol.write_bytes(tam)
        for sinir, hata in ((len(tam) - 1, "paket boyutu"), (len(ham) - 1, "gzip")):
            with patch.dict(ARAC["paket_oku"].__globals__, SINIR=sinir):
                self.ret(hata)
        with patch.dict(ARAC["paket_oku"].__globals__, SINIR=len(ham)):
            self.denetle()

    def test_tar_ve_komut_satiri(self):
        if sys.platform in ("linux", "darwin"):
            # Ubuntu sürüm işi varsayılan GNU tar kullanır. macOS'ta aynı
            # biçimi seç ve AppleDouble üyelerinin eklenmesini önle.
            tar = ["tar"]
            if b"bsdtar" in subprocess.check_output(["tar", "--version"]):
                tar.append("--format=gnutar")
            for ad in (LINUX, MAC, WIN):
                dizin = self.dizin(ad)
                if ad != WIN:
                    for isim in ("dil", "dillsp"):
                        (dizin / isim).chmod(0o755)
                subprocess.run([*tar, "-C", dizin, "-czf", self.yol(ad), "."],
                               env=dict(os.environ, COPYFILE_DISABLE="1"), check=True)
            self.toplamlar()
        subprocess.run([sys.executable, "-I", "-B", BETIK, self.girdi, self.yayin,
                        SHA, ETIKET], check=True, capture_output=True)


if __name__ == "__main__":
    unittest.main()
