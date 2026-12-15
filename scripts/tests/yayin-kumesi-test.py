#!/usr/bin/env python3
"""K-484. Sahte dosya ağacında kaynak, hedef ve bütünlük kontrolleri. İmza testi ayrı."""
import json
from pathlib import Path
import runpy
import tempfile
import unittest

ARAC = runpy.run_path(str(Path(__file__).resolve().parents[1] / "yayin-kumesi.py"))
SHA = "1" * 40
RC = "v1.0.0-rc.5"
DEV = "1.0.0-dev"


class Yayin(unittest.TestCase):
    def setUp(self):
        gecici = tempfile.TemporaryDirectory()
        self.addCleanup(gecici.cleanup)
        self.kok = Path(gecici.name) / "paket"
        self.kok.mkdir()
        self.prova = Path(gecici.name) / "prova"
        for ad, hedef in ARAC["HEDEFLER"].items():
            dizin = self.kok / f"surum-{SHA}-{ad}"
            dizin.mkdir()
            self.yaz(dizin, hedef, DEV)
        self.win = self.kok / f"surum-{SHA}-windows-x86_64"

    def yaz(self, dizin, hedef, surum):
        sha = ARAC["ozet"]
        (dizin / "GIT_SHA").write_text(SHA + "\n", encoding="ascii", newline="\n")
        (dizin / "SHA256SUMS.zee-imza").write_bytes(b"yapisal-test")
        ek = ".exe" if "windows" in hedef else ""
        kaynak = f"https://zee-lang.dev/spdx/surum/{SHA}"
        uri = f"git+https://github.com/merbay-erp/zee@{SHA}"
        ag = [{"name": "dil", "type": "software_Package",
               "verifiedUsing": [{"type": "Hash", "algorithm": "sha256", "hashValue": sha(SHA.encode())}],
               "spdxId": kaynak + "/package/dil", "software_packageVersion": surum,
               "software_downloadLocation": f"git+https://github.com/merbay-erp/zee@{SHA}"}]
        toplam = b""
        konu = []
        for ad in ("dil" + ek, "dillsp" + ek):
            veri = (hedef + ad).encode()
            (dizin / ad).write_bytes(veri)
            toplam += f"{sha(veri)}  {ad}\n".encode()
            konu.append({"name": ad, "digest": {"sha256": sha(veri)}})
            ag.append({"type": "software_File", "spdxId": kaynak + "/file/" + ad, "name": ad, "verifiedUsing": [
                {"type": "Hash", "algorithm": "sha256", "hashValue": sha(veri)}]})
        ad = dizin.name.removeprefix(f"surum-{SHA}-")
        sistem = ARAC["ISLETIM"][ad]
        for isim in (sistem, ARAC["EK_SISTEM"].get(ad)):
            if isim is None:
                continue
            prova = self.prova / f"calisma-ortami-{SHA}-{isim}"
            prova.mkdir(parents=True, exist_ok=True)
            kimlik = {"schema": "zee-build-v1", "source_sha": SHA, "version": surum,
                      "channel": "development" if surum == DEV else "stable",
                      "dirty": False, "source_date": "2026-12-15"}
            rapor = {"sema": "zee-calisma-ortami-1", "sonuc": "gecti", "git_sha": SHA,
                     "os": sistem + ("-15.7-arm64" if isim == "macos-15" else "-test"),
                     "mimari": ARAC["MIMARI"][sistem],
                     "ikililer": {k["name"]: {**k["digest"], "dogrudan": ["KERNEL32.dll"]}
                                  for k in konu},
                     "prova": {"derleme": kimlik, "rust_araclari": "yok", "program_exit": 0,
                               "program_ciktisi": "Dünyaya merhaba\n", "didOpen": "A001",
                               "lsp_initialize_shutdown_exit": "gecti", "lsp_cli_ayni_derleme": True}}
            if isim == "ubuntu-24.04":
                rapor["dagitim"] = {"id": "ubuntu", "surum": "24.04"}
            if sistem == "Windows":
                rapor["crt_sozlesmesi"] = "statik-crt-import-yok"
            (prova / "calisma-ortami.json").write_text(json.dumps(rapor), encoding="utf-8")
        (dizin / "SHA256SUMS").write_bytes(toplam)
        (dizin / "sbom.spdx.json").write_text(json.dumps({"@graph": ag}), encoding="utf-8")
        args = {"gitCommit": SHA, "buildEnvironment": {"gitCommit": SHA},
                "surum": surum, "platform": hedef, "crtLinkage": "static"}
        kopyalar = [{"name": ad, "digest": {"sha256": sha(toplam)}}
                    for ad in ("SHA256SUMS", "SHA256SUMS.ikinci-klon")]
        belge = {"_type": "https://in-toto.io/Statement/v1",
                 "predicateType": "https://slsa.dev/provenance/v1", "subject": konu,
                 "predicate": {"buildDefinition": {
                     "externalParameters": args,
                     "resolvedDependencies": [{"uri": uri, "digest": {"gitCommit": SHA}}]},
                               "zeeTekrarUretim": {"ikiTemizKlonEsit": True},
                               "runDetails": {"byproducts": kopyalar}}}
        (dizin / "provenance.intoto.json").write_text(json.dumps(belge), encoding="utf-8")

    def denetle(self, etiket=RC, surum=DEV):
        ARAC["denetle"](self.kok, self.prova, SHA, etiket, surum)

    def test_kararli_ve_aday_ayri(self):
        self.denetle()
        with self.assertRaisesRegex(ValueError, "etiket"):
            self.denetle("v1.0.0", DEV)
        with self.assertRaisesRegex(ValueError, "etiket"):
            self.denetle("v1.1.0-rc.1", DEV)
        for ad, hedef in ARAC["HEDEFLER"].items():
            self.yaz(self.kok / f"surum-{SHA}-{ad}", hedef, "1.0.0")
        self.denetle("v1.0.0", "1.0.0")

    def test_hazirlik_surumu_bes_ortamda_da_kararli_yayin_sayilmaz(self):
        for ad, hedef in ARAC["HEDEFLER"].items():
            self.yaz(self.kok / f"surum-{SHA}-{ad}", hedef, "1.0.0")
        for dosya in self.prova.glob("*/calisma-ortami.json"):
            veri = json.loads(dosya.read_bytes())
            veri["prova"]["derleme"]["channel"] = "beta"
            dosya.write_text(json.dumps(veri), encoding="utf-8")
        for ad, sistem in ARAC["ISLETIM"].items():
            for ortam in (sistem, ARAC["EK_SISTEM"].get(ad)):
                if ortam is None:
                    continue
                dosya = self.prova / f"calisma-ortami-{SHA}-{ortam}" / "calisma-ortami.json"
                veri = json.loads(dosya.read_bytes())
                ozetler = {k: v["sha256"] for k, v in veri["ikililer"].items()}
                kimlik = ARAC["tatbikat_denetle"](self.prova, ortam, sistem, SHA, "1.0.0", False, ozetler)
                self.assertEqual(kimlik["channel"], "beta")
        with self.assertRaisesRegex(ValueError, "derleme kanalı"):
            self.denetle("v1.0.0", "1.0.0")

    def test_eksik_fazla_ve_yanlis_platform(self):
        baska = self.win.rename(self.kok / "baska")
        with self.assertRaisesRegex(ValueError, "platform"):
            self.denetle()
        baska.rename(self.win)
        fazladan = self.win / "fazladan"
        fazladan.touch()
        with self.assertRaisesRegex(ValueError, "dosya"):
            self.denetle()
        fazladan.unlink()
        (self.win / "SHA256SUMS.zee-imza").unlink()
        with self.assertRaisesRegex(ValueError, "dosya"):
            self.denetle()

    def test_ayni_sha_farkli_kurulum(self):
        rapor = self.prova / f"calisma-ortami-{SHA}-Linux" / "calisma-ortami.json"
        veri = json.loads(rapor.read_bytes())
        veri["ikililer"]["dil"]["sha256"] = "0" * 64
        rapor.write_text(json.dumps(veri), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "tatbikat"):
            self.denetle()

    def test_bes_ortam_tam_kume(self):
        mac = self.prova / f"calisma-ortami-{SHA}-macos-15"
        yedek = mac.rename(self.kok.parent / "yedek")
        with self.assertRaisesRegex(ValueError, "tatbikat kümesi"):
            self.denetle()
        yedek.rename(mac)
        (self.prova / "eski").mkdir()
        with self.assertRaisesRegex(ValueError, "tatbikat kümesi"):
            self.denetle()

    def test_tatbikat_kaynak_sistem_ve_davranis_kaniti(self):
        for ad, alan, deger in [
            ("Windows", "crt_sozlesmesi", "eksik"),
            ("Windows", "ikililer/dil.exe/dogrudan", ["VCRUNTIME140.dll"]),
            ("Windows", "mimari", "ARM64"),
            ("Windows", "ikililer/dil.exe/dogrudan", []),
            ("Linux", "os", "Windows-11"),
            ("ubuntu-24.04", "dagitim/surum", "26.04"),
            ("macos-15", "os", "macOS-26.0"),
            ("macos-15", "ikililer/dillsp/sha256", "0" * 64),
            ("macOS", "prova/derleme/source_sha", "2" * 40),
            ("macOS", "prova/derleme/source_date", "2026-12-16"),
            ("Linux", "prova/derleme/channel", "stable"),
            ("macOS", "prova/derleme/version", "1.0.0"),
            ("Windows", "prova/derleme/dirty", 0),
            ("Linux", "prova/rust_araclari", "var"),
            ("ubuntu-24.04", "prova/program_exit", False),
            ("Linux", "prova/program_ciktisi", ""),
            ("Windows", "prova/didOpen", "A002"),
            ("macOS", "prova/lsp_initialize_shutdown_exit", "kaldi"),
            ("macos-15", "prova/lsp_cli_ayni_derleme", 1),
        ]:
            with self.subTest(ad=ad, alan=alan):
                yol = self.prova / f"calisma-ortami-{SHA}-{ad}" / "calisma-ortami.json"
                eski = yol.read_bytes()
                veri = kayit = json.loads(eski)
                *bas, son = alan.split("/")
                for anahtar in bas:
                    kayit = kayit[anahtar]
                kayit[son] = deger
                yol.write_text(json.dumps(veri), encoding="utf-8")
                with self.assertRaises(ValueError):
                    self.denetle()
                yol.write_bytes(eski)

    def test_yinelenen_alan_reddi(self):
        for ad in ("provenance.intoto.json", "sbom.spdx.json"):
            yol = self.win / ad
            eski = yol.read_bytes()
            yol.write_bytes(b'{"isim":1,"isim":1,' + eski[1:])
            with self.assertRaisesRegex(ValueError, "Yinelenen"):
                self.denetle()
            yol.write_bytes(eski)

    def test_uyusmayan_kanit(self):
        for ad, once, sonra in [
            ("provenance.intoto.json", b"x86_64-pc-windows-msvc", b"x86_64-unknown-linux-gnu"),
            ("provenance.intoto.json", b"true", b"false"),
            ("provenance.intoto.json", b"ikinci-klon", b"baska"),
            ("provenance.intoto.json", b"static", b"dynamic"),
            ("provenance.intoto.json", b"merbay-erp", b"baska"),
            ("sbom.spdx.json", b"software_File", b"software_Package"),
            ("sbom.spdx.json", b"software_Package", b"software_File"),
            ("sbom.spdx.json", SHA.encode(), b"2" * 40),
            ("sbom.spdx.json", b"dillsp.exe", b"baska.exe"),
            ("GIT_SHA", SHA.encode(), b"2" * 40),
            ("dil.exe", b"dil", b"degisti"),
            ("SHA256SUMS", b"dil.exe", b"dillsp.exe"),
        ]:
            with self.subTest(ad=ad, once=once):
                yol = self.win / ad
                eski = yol.read_bytes()
                self.assertIn(once, eski)
                yol.write_bytes(eski.replace(once, sonra, 1))
                with self.assertRaises(ValueError):
                    self.denetle()
                yol.write_bytes(eski)


if __name__ == "__main__":
    unittest.main()
