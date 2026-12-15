#!/usr/bin/env python3
"""K-192/K-496. Paket, kurulu CLI ve LSP kayıtlarının kabul ve ret koşulları."""
import hashlib
import json
import os
import runpy
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "calisma-ortami-denetle.py"
SHA = "1" * 40


class RetTestleri(unittest.TestCase):
    def setUp(self):
        self.gecici = tempfile.TemporaryDirectory(prefix="zee-ortam-ret-")
        self.addCleanup(self.gecici.cleanup)
        self.kok = Path(self.gecici.name)
        self.artefakt = self.kok / "artefakt"
        self.artefakt.mkdir()
        self.rapor = self.kok / "rapor.json"
        self.ad = "dil.exe" if sys.platform == "win32" else "dil"
        self.ikili = self.artefakt / self.ad
        self.ikili.write_bytes(b"calistirilamaz test verisi")
        (self.artefakt / "GIT_SHA").write_text(SHA + "\n", encoding="ascii")
        self.kayit = hashlib.sha256(self.ikili.read_bytes()).hexdigest() + "  " + self.ad
        (self.artefakt / "SHA256SUMS").write_text(self.kayit + "\n", encoding="ascii")

    def ret(self, sha, neden):
        sonuc = subprocess.run([sys.executable, str(SCRIPT), "--artefakt", str(self.artefakt),
                                "--kurulu", str(self.artefakt), "--rapor", str(self.rapor),
                                "--beklenen-sha", sha], capture_output=True, timeout=10,
                                env=dict(os.environ, PYTHONIOENCODING="ascii:strict"))
        self.assertEqual(sonuc.returncode, 1, sonuc.stderr.decode("utf-8", errors="replace"))
        rapor = json.loads(self.rapor.read_text(encoding="utf-8"))
        self.assertEqual(rapor["sonuc"], "kaldi")
        self.assertIn(neden, rapor["hata"])
        self.assertNotIn("prova", rapor)

    def test_farkli_kaynak_sha_ikiliden_once_reddedilir(self):
        self.ret("2" * 40, "GIT_SHA beklenen")

    def test_bozulmus_ikili_calistirilmadan_reddedilir(self):
        self.ikili.write_bytes(b"degistirilmis test verisi")
        self.ret(SHA, "özetiyle uyuşmuyor")

    def test_yinelenen_checksum_calistirmadan_reddedilir(self):
        (self.artefakt / "SHA256SUMS").write_text(self.kayit + "\n" + self.kayit + "\n", encoding="ascii")
        self.ret(SHA, "tekilliği geçersiz")


class ProvaTestleri(unittest.TestCase):
    def setUp(self):
        self.arac = runpy.run_path(str(SCRIPT))
        self.derleme = dict(schema="zee-build-v1", source_sha=SHA, version="1.0.0-dev",
                            dirty=False, source_date="2026-12-14", channel="development")
        self.sunucu = dict(name="dillsp", version=self.derleme["version"], zeeBuild=dict(self.derleme))
        self.ilk = {"id": 1, "result": {"capabilities": {"textDocumentSync": 2}, "serverInfo": self.sunucu}}
        self.tani = {"method": "textDocument/publishDiagnostics",
                     "params": {"diagnostics": [{"code": "A001", "message": "Bilinmeyen öğe"}]}}
        self.son = {"id": 2, "result": None}
        self.metin = "dil 1.0.0-dev (111111111111, 2026-12-14, development)"

    def komut(self, komut, *, ortam, girdi=None):
        self.assertEqual(ortam, {"PATH": "yalıtılmış"})
        if komut[1:] == ["sürüm", "--json"]:
            return json.dumps(self.derleme).encode()
        if komut[1:] == ["sürüm"]:
            return self.metin.encode()
        if komut[1:] and komut[1] == "çalıştır":
            self.kaynak = Path(komut[2])
            self.assertEqual(self.kaynak.read_text(encoding="utf-8"), '"Dünyaya merhaba" yaz\n')
            return "Dünyaya merhaba\n".encode()
        self.assertEqual(len(komut), 1)
        istekler = self.arac["lsp_cevaplari"](girdi)
        self.assertEqual([i["method"] for i in istekler],
                         ["initialize", "initialized", "textDocument/didOpen", "shutdown", "exit"])
        uri = self.kaynak.with_name("tani.dil").as_uri()
        self.assertEqual(istekler[2]["params"]["textDocument"],
                         dict(uri=uri, languageId="dil", version=1, text="bilinmeyeni yaz\n"))
        tani = {**self.tani, "params": {"uri": uri, **self.tani["params"]}}
        return b"".join(self.arac["lsp_cerceve"]({"jsonrpc": "2.0", **r})
                        for r in (self.ilk, tani, self.son))

    def prova(self):
        islev = self.arac["prova"]
        with patch.dict(islev.__globals__, {"rustsiz_ortam": lambda: {"PATH": "yalıtılmış"},
                                            "calistir": self.komut}):
            return islev("dil", "dillsp", SHA, "1.0.0-dev")

    def test_kurulu_ikililer_tani_ve_kimlik_kaniti(self):
        self.assertEqual(self.prova(), {
            "path": "yalıtılmış", "rust_araclari": "yok", "surum": self.metin,
            "program_ciktisi": "Dünyaya merhaba\n", "program_exit": 0,
            "lsp_initialize_shutdown_exit": "gecti", "derleme": self.derleme,
            "lsp_cli_ayni_derleme": True, "didOpen": "A001"})

    def test_cli_kaynak_surum_ve_temizlik_kosullari(self):
        for alanlar in [dict(source_sha="2" * 40), dict(version="1.0.1"), dict(schema="gecersiz"),
                        dict(dirty=True), dict(dirty=0), dict(source_date="2026-02-29"), dict(channel="")]:
            with self.subTest(alanlar=alanlar), patch.dict(self.derleme, alanlar), self.assertRaises(ValueError):
                self.arac["derleme_kimligi"](json.dumps(self.derleme).encode(), SHA, "1.0.0-dev")
        self.metin = "dil 1.0.1 (farklı)"
        with self.assertRaisesRegex(ValueError, "sürüm"):
            self.prova()

    def test_rapor_kaynak_ve_surumu_provenance_ile_karsilastirir(self):
        with tempfile.TemporaryDirectory() as dizin:
            klasor = Path(dizin)
            (klasor / "GIT_SHA").write_bytes(SHA.encode())
            ozetler = []
            for ad in ["dil", "dillsp"]:
                ikili = klasor / (ad + (".exe" if sys.platform == "win32" else ""))
                ikili.write_bytes(ad.encode())
                ozetler.append(f"{hashlib.sha256(ikili.read_bytes()).hexdigest()}  {ikili.name}\n")
            (klasor / "SHA256SUMS").write_bytes("".join(ozetler).encode())
            rapor = klasor / "rapor.json"
            argv = [str(SCRIPT), "--artefakt", dizin, "--kurulu", dizin,
                    "--rapor", str(rapor), "--beklenen-sha", SHA]
            islev = self.arac["main"]
            yardimcilar = {"rustsiz_ortam": lambda: {"PATH": "yalıtılmış"}, "calistir": self.komut,
                           "bagimliliklar": lambda _: {"dogrudan": ["KERNEL32.dll"]}}
            for sha, surum, kod in [(SHA, "1.0.0-dev", 0), ("2" * 40, "1.0.0-dev", 1), (SHA, "1.1.0", 1)]:
                parametreler = dict(gitCommit=sha, surum=surum, crtLinkage="static")
                belge = {"predicate": {"buildDefinition": {"externalParameters": parametreler}}}
                (klasor / "provenance.intoto.json").write_bytes(json.dumps(belge).encode())
                with self.subTest(sha=sha, surum=surum), patch.object(sys, "argv", argv), \
                        patch.dict(islev.__globals__, yardimcilar), patch("builtins.print"):
                    self.assertEqual(islev(), kod)
                    sonuc = json.loads(rapor.read_bytes())
                    if kod == 0:
                        self.assertEqual(sonuc["prova"]["derleme"], self.derleme)
                        self.assertEqual(sonuc["prova"]["didOpen"], "A001")
                    else:
                        self.assertNotIn("prova", sonuc)

    def test_lsp_kimligi_uyusmazligi_ve_tek_tani(self):
        for nesne, fark in [(self.sunucu, {"version": "1.0.1"}),
                            (self.sunucu["zeeBuild"], {"source_sha": "2" * 40}),
                            (self.sunucu["zeeBuild"], {"dirty": 0}),
                            (self.sunucu["zeeBuild"], {"channel": "stable"}),
                            (self.tani["params"], {"uri": "file:///baska.dil"}),
                            (self.tani["params"], {"diagnostics": [{"code": "A001"}] * 2}),
                            (self.tani, {"id": 1}), (self.ilk, {"id": True}),
                            (self.son, {"error": {}})]:
            with self.subTest(fark=fark), patch.dict(nesne, fark), self.assertRaises(ValueError):
                self.prova()

    def test_cerceve_uzunlugu_ve_json_nesnesi(self):
        oku = self.arac["lsp_cevaplari"]
        iyi = self.arac["lsp_cerceve"]({"jsonrpc": "2.0", "id": 1, "result": "ö"})
        cift = b'{"jsonrpc":"2.0","id":3,"id":1}'
        for bozuk in [iyi[:-1], iyi + b"x", b"Content-Length: 1\r\n" + iyi,
                      b"Content-Length: 8388609\r\n\r\n{}", iyi.replace(b"2.0", b"1.0"),
                      b"Content-Length: %d\r\n\r\n" % len(cift) + cift]:
            with self.subTest(bozuk=bozuk), self.assertRaises(ValueError):
                oku(bozuk)


class CrtTestleri(unittest.TestCase):
    def test_statik_crt_dinamik_crt_importunu_reddeder(self):
        denetle = runpy.run_path(str(SCRIPT))["statik_crt_denetle"]
        for dll in ("VCRUNTIME140.dll", "MSVCP140.dll", "ucrtbase.dll", "msvcrt.dll",
                    "api-ms-win-crt-runtime-l1-1-0.dll"):
            with self.subTest(dll=dll), self.assertRaisesRegex(ValueError, "dinamik CRT"):
                denetle({"dil.exe": {"dogrudan": ["KERNEL32.dll", dll]}})

    def test_eski_gercek_windows_raporu_statik_crt_sozunu_karsilamaz(self):
        yol = SCRIPT.parent.parent / "compiler/tests/fixtures/calisma-ortami-v1/30dcfaeec34f2bb992719f7a210bdf3138a226b0/windows.json"
        rapor = json.loads(yol.read_bytes())
        with self.assertRaisesRegex(ValueError, "dinamik CRT"):
            runpy.run_path(str(SCRIPT))["statik_crt_denetle"](rapor["ikililer"])

    def test_statik_crt_sistem_dlllerini_kabul_eder(self):
        runpy.run_path(str(SCRIPT))["statik_crt_denetle"]({
            "dil.exe": {"dogrudan": ["KERNEL32.dll", "WS2_32.dll", "bcrypt.dll"]},
            "dillsp.exe": {"dogrudan": ["ADVAPI32.dll"]},
        })


if __name__ == "__main__":
    unittest.main()
