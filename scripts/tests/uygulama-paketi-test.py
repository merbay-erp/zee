#!/usr/bin/env python3
"""K-454: örnek uygulamayı bu makinede paketler, kurar, çalıştırır ve kaldırır.

    python3 -I scripts/tests/uygulama-paketi-test.py --artefakt SÜRÜM_KLASÖRÜ

İmza anahtarı geçici klasörde üretilir ve testle birlikte silinir.
"""
import argparse
import hashlib
import io
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zipfile

DEPO = Path(__file__).resolve().parents[2]
ORNEK = DEPO / "scripts/fixtures/yerel-paket-ornegi"
WINDOWS = os.name == "nt"
PLATFORM = {"Windows": "windows", "Darwin": "macos"}.get(platform.system(), "linux")
IKILI = "dil.exe" if WINDOWS else "dil"
ARTEFAKT = None


def kos(*komut, **ek):
    sonuc = subprocess.run([str(k) for k in komut], capture_output=True, check=False, **ek)
    return sonuc.returncode, (sonuc.stdout + sonuc.stderr).decode("utf-8", "replace")


def ozet(yol):
    return hashlib.sha256(Path(yol).read_bytes()).hexdigest()


class Paket(unittest.TestCase):
    def setUp(self):
        gecici = tempfile.TemporaryDirectory(prefix="zee paket ")
        self.addCleanup(gecici.cleanup)
        self.kok = Path(gecici.name)
        self.anahtar = self.kok / "anahtar"
        kod, metin = kos("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "", "-f", self.anahtar)
        self.assertEqual(kod, 0, metin)
        acik = " ".join((self.kok / "anahtar.pub").read_text().split()[:2])
        self.imzacilar = self.kok / "imzacilar"
        self.imzacilar.write_bytes(f"ornek {acik}\n".encode())
        self.sahte = self.kok / "sahte"
        self.sahte.mkdir()
        (self.sahte / IKILI).write_bytes(b"sahte ikili\r\n\xff\x00\x1a")
        (self.sahte / "SHA256SUMS").write_bytes(f"{ozet(self.sahte / IKILI)}  {IKILI}\n".encode())

    def paketle(self, cikti, uygulama=ORNEK, artefakt=None):
        kod, metin = kos(
            sys.executable, "-I", DEPO / "scripts/uygulama-paketi.py",
            "--uygulama", uygulama, "--artefakt", artefakt or self.sahte,
            "--platform", PLATFORM, "--anahtar", self.anahtar, "--cikti", self.kok / cikti,
        )
        uzanti = "zip" if WINDOWS else "tar.gz"
        return kod, metin, self.kok / cikti / f"selam-0.1.0-{PLATFORM}.{uzanti}"

    def kur(self, paket, hedef, imzaci="ornek"):
        if WINDOWS:
            return kos(
                "powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                DEPO / "scripts/uygulama-kur.ps1", "-Paket", paket, "-Imzacilar", self.imzacilar,
                "-Imzaci", imzaci, "-Hedef", hedef,
            )
        return kos(
            "bash", DEPO / "scripts/uygulama-kur.sh", "--paket", paket, "--imzacilar", self.imzacilar,
            "--imzaci", imzaci, "--hedef", hedef,
        )

    def kaldir(self, hedef, kayit):
        if WINDOWS:
            return kos(
                "powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                DEPO / "scripts/uygulama-kaldir.ps1", "-Hedef", hedef, "-Kayit", kayit,
            )
        return kos("bash", DEPO / "scripts/uygulama-kaldir.sh", "--hedef", hedef, "--kayit", kayit)

    def imzala(self, paket):
        imza = subprocess.run(
            ["ssh-keygen", "-Y", "sign", "-q", "-f", str(self.anahtar), "-n", "zee-uygulama-paketi"],
            input=paket.read_bytes(), capture_output=True, check=True,
        )
        Path(f"{paket}.sig").write_bytes(imza.stdout)

    def test_gercek_calisma_zamaniyla_kur_calistir_kaldir(self):
        kod, metin, paket = self.paketle("gercek", artefakt=ARTEFAKT)
        self.assertEqual(kod, 0, metin)
        hedef = self.kok / "kurulu uygulama"
        kod, metin = self.kur(paket, hedef)
        self.assertEqual(kod, 0, metin)
        kayit = (hedef / "KURULUM.tsv").read_text(encoding="utf-8")
        self.assertIn(f"# ad=selam surum=0.1.0 platform={PLATFORM}", kayit)
        self.assertIn(f"# imzaci=ornek paket_sha256={ozet(paket)}", kayit)
        self.assertIn(f"calisma-zamani/{IKILI}\t{ozet(Path(ARTEFAKT) / IKILI)}", kayit)
        if WINDOWS:
            baslat = ("powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", hedef / "baslat.ps1")
        else:
            baslat = (hedef / "baslat",)
        kod, metin = kos(*baslat, cwd=self.kok)
        self.assertEqual(kod, 0, metin)
        self.assertIn("paketten geldim", metin)
        kod, metin = self.kur(paket, hedef)
        self.assertNotEqual(kod, 0, "üzerine kurulmamalı")

        bizim = hedef / "uygulama/kullanici.txt"
        bizim.write_text("kullanıcının dosyası", encoding="utf-8")
        ana = hedef / "uygulama/ana.dil"
        asil = ana.read_bytes()
        ana.write_bytes(asil + b"# fark\n")
        kod, metin = self.kaldir(hedef, self.kok / "silinen.tsv")
        self.assertNotEqual(kod, 0)
        self.assertTrue((hedef / "calisma-zamani" / IKILI).is_file(), "değişmiş kurulumda silme yok")
        self.assertFalse((self.kok / "silinen.tsv").exists())
        ana.write_bytes(asil)
        kod, metin = self.kaldir(hedef, self.kok / "silinen.tsv")
        self.assertEqual(kod, 0, metin)
        kalan = [y for y in hedef.rglob("*") if y.is_file()]
        self.assertEqual(kalan, [bizim])
        beklenen = {s.split("\t")[0] for s in kayit.splitlines() if not s.startswith("#")} | {"KURULUM.tsv"}
        silinen = (self.kok / "silinen.tsv").read_text(encoding="utf-8").splitlines()
        self.assertEqual({s.split("\t")[0] for s in silinen}, beklenen)

    def test_ayni_girdi_ayni_arsivi_ve_imzayi_verir(self):
        kopya = self.kok / "kopya"
        shutil.copytree(ORNEK, kopya)
        for yol in kopya.rglob("*"):
            os.utime(yol, (1_000_000_000, 1_000_000_000))
        (kopya / "gizli.env").write_text("bildirilmedi")
        _, _, bir = self.paketle("bir")
        _, _, iki = self.paketle("iki", uygulama=kopya)
        self.assertEqual(bir.read_bytes(), iki.read_bytes())
        self.assertEqual(Path(f"{bir}.sig").read_bytes(), Path(f"{iki}.sig").read_bytes())
        if WINDOWS:
            adlar = zipfile.ZipFile(iki).namelist()
        else:
            adlar = tarfile.open(iki).getnames()
        self.assertFalse([a for a in adlar if "gizli" in a])

    def test_yabanci_imza_ve_bozuk_arsiv_kurulmaz(self):
        _, _, paket = self.paketle("p")
        kod, metin = self.kur(paket, self.kok / "h1", imzaci="baska")
        self.assertNotEqual(kod, 0, metin)
        paket.write_bytes(paket.read_bytes() + b"x")
        kod, metin = self.kur(paket, self.kok / "h2")
        self.assertNotEqual(kod, 0, metin)
        artik = [y.name for y in self.kok.iterdir() if y.name in ("h1", "h2") or y.name.startswith(".zee")]
        self.assertEqual(artik, [], "ret artık bırakmamalı")

    def test_imzali_ama_envanter_disi_ya_da_disari_cikan_dosya_kurulmaz(self):
        _, _, paket = self.paketle("p")
        for ek in (f"selam-0.1.0-{PLATFORM}/fazla.txt", "../disari.txt"):
            bozuk = self.kok / ("bozuk.zip" if WINDOWS else "bozuk.tar.gz")
            if WINDOWS:
                shutil.copyfile(paket, bozuk)
                with zipfile.ZipFile(bozuk, "a") as arsiv:
                    arsiv.writestr(ek, "x")
            else:
                with tarfile.open(paket) as eski, tarfile.open(bozuk, "w:gz") as yeni:
                    for uye in eski.getmembers():
                        yeni.addfile(uye, eski.extractfile(uye))
                    bilgi = tarfile.TarInfo(ek)
                    bilgi.size = 1
                    yeni.addfile(bilgi, io.BytesIO(b"x"))
            self.imzala(bozuk)
            kod, metin = self.kur(bozuk, self.kok / "h")
            self.assertNotEqual(kod, 0, ek)
            self.assertIn("RET", metin)
            self.assertFalse((self.kok / "h").exists())
            self.assertFalse(list(self.kok.rglob("disari.txt")))

    def test_bildirim_ve_calisma_zamani_retleri(self):
        for satir in ("../sir", "/etc/hosts", "yok.txt", "a\\b", "Proje.dil\nproje.dil"):
            kopya = self.kok / "u"
            shutil.copytree(ORNEK, kopya)
            with (kopya / "paket-varliklari.txt").open("a", encoding="utf-8") as dosya:
                dosya.write(satir + "\n")
            kod, metin, _ = self.paketle("c", uygulama=kopya)
            self.assertEqual(kod, 1, satir)
            self.assertIn("RET", metin)
            shutil.rmtree(kopya)
        (self.sahte / IKILI).write_bytes(b"baska")
        kod, metin, _ = self.paketle("c")
        self.assertEqual(kod, 1)
        self.assertIn("SHA256SUMS", metin)
        self.assertFalse((self.kok / "c").exists())


if __name__ == "__main__":
    ayristirici = argparse.ArgumentParser()
    ayristirici.add_argument("--artefakt", required=True)
    ARTEFAKT = ayristirici.parse_args().artefakt
    sys.stderr.reconfigure(encoding="utf-8")
    unittest.main(argv=[sys.argv[0]])
