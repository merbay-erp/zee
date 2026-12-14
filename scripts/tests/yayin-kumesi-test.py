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
        sistem = ARAC["ISLETIM"][dizin.name.removeprefix(f"surum-{SHA}-")]
        prova = self.prova / f"calisma-ortami-{SHA}-{sistem}"
        prova.mkdir(parents=True, exist_ok=True)
        rapor = {"sema": "zee-calisma-ortami-1", "sonuc": "gecti", "git_sha": SHA,
                 "ikililer": {k["name"]: k["digest"] for k in konu}}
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
