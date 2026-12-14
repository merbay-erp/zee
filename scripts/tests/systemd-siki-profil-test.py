#!/usr/bin/env python3
"""K-483. Şablon ve ölçüm doğrulayıcısı, gerçek systemd koşusu ayrıca CI'da."""
import errno
import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

BETIK = Path(__file__).resolve().parents[1] / "systemd-adli-soket-olcumu.py"
SPEC = importlib.util.spec_from_file_location("olcum", BETIK)
olcum = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(olcum)

DURUM = """Uid: 1001 1001 1001 1001
CapInh: 0000000000000000
CapPrm: 0000000000000000
CapEff: 0000000000000000
CapBnd: 0000000000000000
CapAmb: 0000000000000000
NoNewPrivs: 1
Seccomp: 2
Seccomp_filters: 5
"""


class SikiProfil(unittest.TestCase):
    def setUp(self):
        kok = tempfile.TemporaryDirectory()
        self.addCleanup(kok.cleanup)
        self.proje = Path(kok.name)

    def test_iki_sablon_ayni_profili_korur(self):
        _, web, baglanti = olcum.sablonlar()
        for hizmet in (web, baglanti):
            def degerler(alan):
                return [s.partition("=")[2] for s in hizmet.splitlines()
                        if s.startswith(alan + "=")]
            for alan in ("NoNewPrivileges", "MemoryDenyWriteExecute", "LockPersonality",
                         "RestrictNamespaces", "RestrictRealtime", "RestrictSUIDSGID",
                         "PrivateDevices", "ProtectKernelTunables", "ProtectKernelModules",
                         "ProtectControlGroups"):
                self.assertEqual(degerler(alan), ["yes"], alan)
            self.assertEqual(degerler("User"), ["@KULLANICI@"])
            self.assertEqual(degerler("CapabilityBoundingSet"), [""])
            self.assertEqual(degerler("AmbientCapabilities"), [""])
            self.assertEqual(degerler("RestrictAddressFamilies"), ["AF_UNIX AF_INET AF_INET6"])
            self.assertEqual(degerler("SystemCallArchitectures"), ["native"])
            self.assertEqual(degerler("SystemCallFilter"),
                             ["@system-service", "~@privileged @resources"])
            self.assertEqual(degerler("ProtectSystem"), ["strict"])
            self.assertEqual(degerler("ReadWritePaths"), ["@PROJE_KOKU@/.zee"])
            self.assertEqual(degerler("UMask"), ["0077"])
            self.assertEqual(degerler("ExecStartPre"), [])

    def test_yazilabilir_kaynak_ve_yanlis_hata_kabul_edilmez(self):
        kurulum = olcum.Kurulum("/dil", self.proje, 8080, [])
        hizmet, = kurulum.birimler.values()
        self.assertIn("ExecStartPre=/usr/bin/python3 -I -B ./k483.py\n", hizmet)
        self.assertIn(f"ReadWritePaths={self.proje}/.zee\n", hizmet)
        for hata in ("proje kökü yazılabilir", "FileExistsError"):
            with self.subTest(hata=hata):
                # İlk deneme dosyayı oluşturur, ikinci EEXIST alır.
                islem = subprocess.run([sys.executable, "-I", "-B", "k483.py"],
                                       cwd=self.proje, capture_output=True, text=True, timeout=5)
                self.assertNotEqual(islem.returncode, 0)
                self.assertIn(hata, islem.stderr)
                self.assertFalse((self.proje / ".zee/k483-sonuc").exists())

    def test_yalniz_erofs_isaret_uretir(self):
        # Yalnız hata işleme dalı için benzetim. Gerçek EROFS Linux işinde aranır.
        kaynak = compile(olcum.YAZMA_DENEYI, "k483.py", "exec")
        with patch.object(Path, "write_bytes", autospec=True) as kayit:
            with patch.object(Path, "open", side_effect=PermissionError(errno.EACCES, "deney")):
                with self.assertRaises(PermissionError):
                    exec(kaynak, {})
                kayit.assert_not_called()
            with patch.object(Path, "open", side_effect=OSError(errno.EROFS, "deney")):
                exec(kaynak, {})
                kayit.assert_called_once_with(Path(".zee/k483-sonuc"), b"EROFS")

    def test_surec_ve_dosya_kaniti_birlikte_gerekir(self):
        def gecti(status):
            return olcum.profil_durumu(status, self.proje)["gecti"]
        self.assertFalse(gecti(DURUM))
        (self.proje / ".zee").mkdir()
        isaret = self.proje / ".zee/k483-sonuc"
        isaret.write_bytes(b"EACCES")
        self.assertFalse(gecti(DURUM))
        isaret.write_bytes(b"EROFS")
        self.assertTrue(gecti(DURUM))
        for satir in DURUM.splitlines():
            with self.subTest(eksik=satir):
                self.assertFalse(gecti(DURUM.replace(satir, "")))
            alan = satir.split(":")[0]
            yanlis = "0000000000000001" if alan.startswith("Cap") else "0"
            with self.subTest(yanlis=alan):
                self.assertFalse(gecti(DURUM.replace(satir, f"{alan}: {yanlis}")))
        for uid in ("0 0 0 0", "1001 0 1001 1001", "1001 1001 1001 1002"):
            self.assertFalse(gecti(DURUM.replace("1001 1001 1001 1001", uid)))
        (self.proje / "k483-yasak").touch()
        self.assertFalse(gecti(DURUM))


if __name__ == "__main__":
    unittest.main()
