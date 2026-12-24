#!/usr/bin/env python3
"""K-538: ortam önkoşulu ölçümü ürün kuralıyla aynı kararı verir; stdlib only."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ARAC = Path(__file__).resolve().parent.parent / "ortam-onkosulu.py"


class OrtamOnkosuluTest(unittest.TestCase):
    def setUp(self):
        self.gecici = tempfile.TemporaryDirectory()
        self.addCleanup(self.gecici.cleanup)
        self.kok = Path(self.gecici.name)

    def proc(self, deger):
        kok = self.kok / f"proc-{len(list(self.kok.iterdir()))}"
        (kok / "sys" / "fs").mkdir(parents=True)
        if deger is not None:
            (kok / "sys" / "fs" / "protected_hardlinks").write_text(deger)
        return kok

    def kos(self, *argumanlar):
        sonuc = subprocess.run([sys.executable, "-I", "-B", str(ARAC), *argumanlar],
                               capture_output=True, text=True, encoding="utf-8", check=False)
        return sonuc.returncode, json.loads(sonuc.stdout), sonuc.stderr

    def test_koruma_acik_uygundur(self):
        for deger in ("1\n", "1", "2\n"):
            kod, rapor, hata = self.kos("--platform", "linux", "--proc", str(self.proc(deger)))
            self.assertEqual((kod, hata), (0, ""))
            self.assertEqual(rapor["schema"], "zee-ortam-onkosulu-1")
            self.assertEqual(rapor["sonuc"], "uygun")
            self.assertEqual(rapor["denetimler"][0]["durum"], "saglandi")
            self.assertEqual(rapor["denetimler"][0]["deger"], deger.strip())

    def test_koruma_kapali_urun_hatasi_degil_ortam_uyumsuzlugudur(self):
        kod, rapor, hata = self.kos("--platform", "linux", "--proc", str(self.proc("0\n")))
        self.assertEqual(kod, 3)
        self.assertEqual(rapor["sonuc"], "uyumsuz")
        self.assertEqual(rapor["denetimler"][0]["durum"], "saglanmadi")
        self.assertIn("ORTAM UYUMSUZLUĞU (ürün hatası değil): fs.protected_hardlinks", hata)
        self.assertIn("Çekirdek ayarını gevşetme ve testleri atlama", hata)

    def test_proc_yoksa_uyumsuzdur(self):
        kod, rapor, hata = self.kos("--platform", "linux", "--proc", str(self.proc(None)))
        self.assertEqual(kod, 3)
        self.assertEqual(rapor["denetimler"][0]["durum"], "saglanmadi")
        self.assertIn("/proc bağlı değil", hata)

    @unittest.skipIf(os.name != "posix" or os.geteuid() == 0, "izin reddi root'ta oluşmaz")
    def test_okuma_izni_yoksa_bilinmiyor_ve_uygundur(self):
        kok = self.proc("1\n")
        dosya = kok / "sys" / "fs" / "protected_hardlinks"
        dosya.chmod(0)
        self.addCleanup(dosya.chmod, 0o600)
        kod, rapor, hata = self.kos("--platform", "linux", "--proc", str(kok))
        self.assertEqual((kod, hata), (0, ""))
        self.assertEqual(rapor["denetimler"][0]["durum"], "bilinmiyor")
        self.assertEqual(rapor["sonuc"], "uygun")

    def test_linux_disinda_uygulanmaz(self):
        for platform in ("darwin", "win32"):
            kod, rapor, hata = self.kos("--platform", platform, "--proc", str(self.proc("0")))
            self.assertEqual((kod, hata), (0, ""))
            self.assertEqual(rapor["denetimler"][0]["durum"], "uygulanmaz")

    def test_rapor_var_olan_dosyanin_ustune_yazmaz(self):
        hedef = self.kok / "rapor.json"
        kok = self.proc("1")
        kod, rapor, _ = self.kos("--platform", "linux", "--proc", str(kok), "--rapor", str(hedef))
        self.assertEqual(kod, 0)
        self.assertEqual(json.loads(hedef.read_text(encoding="utf-8")), rapor)
        ikinci = subprocess.run([sys.executable, "-I", "-B", str(ARAC), "--platform", "linux",
                                 "--proc", str(kok), "--rapor", str(hedef)],
                                capture_output=True, text=True, encoding="utf-8", check=False)
        self.assertNotEqual(ikinci.returncode, 0)
        self.assertEqual(json.loads(hedef.read_text(encoding="utf-8")), rapor)

    def test_urun_kuraliyla_ayni_karar_tablosu(self):
        kaynak = (ARAC.parent.parent / "compiler/src/guvenlik/veri_koku.rs").read_text(encoding="utf-8")
        for parca in ('Ok(deger) if deger.trim() != "0" => Ok(())',
                      "Some(libc::EACCES) | Some(libc::EPERM) => Ok(())",
                      "Some(libc::ENOENT) | Some(libc::ENOTDIR) => Err("):
            self.assertIn(parca, kaynak, "ürün kuralı değişti; ölçüm aracını birlikte güncelle")


if __name__ == "__main__":
    unittest.main()
