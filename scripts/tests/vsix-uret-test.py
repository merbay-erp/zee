#!/usr/bin/env python3
"""K-541: VSIX paketi tekrarlanabilir, kapalı listeli ve kaynakla aynı; stdlib only."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from xml.etree import ElementTree
import zipfile

KOK = Path(__file__).resolve().parent.parent.parent
ARAC = KOK / "scripts" / "vsix-uret.py"
KAYNAK = KOK / "editors" / "vscode"
VSX = "{http://schemas.microsoft.com/developer/vsx-schema/2011}"


class VsixTest(unittest.TestCase):
    def setUp(self):
        self.gecici = tempfile.TemporaryDirectory()
        self.addCleanup(self.gecici.cleanup)
        self.kok = Path(self.gecici.name)
        self.paket = json.loads((KAYNAK / "package.json").read_text(encoding="utf-8"))
        self.ad = f"{self.paket['publisher']}.{self.paket['name']}-{self.paket['version']}.vsix"

    def uret(self, ad):
        hedef = self.kok / ad
        sonuc = subprocess.run([sys.executable, "-I", "-B", str(ARAC), "--cikti", str(hedef)],
                               capture_output=True, text=True, encoding="utf-8", check=False)
        return sonuc, hedef

    def test_iki_uretim_bayt_bayt_aynidir_ve_ozet_dosyasi_dogrudur(self):
        (ilk, a), (ikinci, b) = self.uret("a"), self.uret("b")
        self.assertEqual((ilk.returncode, ikinci.returncode), (0, 0), ilk.stderr + ikinci.stderr)
        veri = (a / self.ad).read_bytes()
        self.assertEqual(veri, (b / self.ad).read_bytes())
        ozet = hashlib.sha256(veri).hexdigest()
        self.assertEqual((a / (self.ad + ".sha256")).read_bytes(),
                         f"{ozet}  {self.ad}\n".encode("utf-8"))
        self.assertEqual(ilk.stdout, f"{self.ad} sha256:{ozet}\n")

    def test_icerik_kapali_listedir_ve_kaynakla_aynidir(self):
        sonuc, hedef = self.uret("a")
        self.assertEqual(sonuc.returncode, 0, sonuc.stderr)
        with zipfile.ZipFile(hedef / self.ad) as arsiv:
            self.assertIsNone(arsiv.testzip())
            adlar = arsiv.namelist()
            self.assertEqual(adlar, [
                "extension.vsixmanifest", "[Content_Types].xml", "extension/LICENSE.txt",
                "extension/README.md", "extension/extension.js", "extension/istemci.js",
                "extension/language-configuration.json", "extension/package.json",
                "extension/syntaxes/dil.tmLanguage.json"])
            for ad in adlar[3:]:
                self.assertEqual(arsiv.read(ad), (KAYNAK / ad[len("extension/"):]).read_bytes(), ad)
            self.assertEqual(arsiv.read("extension/LICENSE.txt"), (KOK / "LICENSE").read_bytes())
            for bilgi in arsiv.infolist():
                self.assertEqual(bilgi.date_time, (1980, 1, 1, 0, 0, 0))
                self.assertEqual(bilgi.external_attr >> 16, 0o100644)
            manifest = ElementTree.fromstring(arsiv.read("extension.vsixmanifest"))
            turler = ElementTree.fromstring(arsiv.read("[Content_Types].xml"))
        kimlik = manifest.find(f"{VSX}Metadata/{VSX}Identity").attrib
        self.assertEqual((kimlik["Id"], kimlik["Version"], kimlik["Publisher"]),
                         (self.paket["name"], self.paket["version"], self.paket["publisher"]))
        motor = [o.attrib["Value"] for o in manifest.iter(f"{VSX}Property")
                 if o.attrib["Id"] == "Microsoft.VisualStudio.Code.Engine"]
        self.assertEqual(motor, [self.paket["engines"]["vscode"]])
        varliklar = {o.attrib["Path"] for o in manifest.iter(f"{VSX}Asset")}
        self.assertLessEqual(varliklar, set(adlar))
        uzantilar = {o.attrib["Extension"] for o in turler}
        self.assertEqual(uzantilar, {Path(a).suffix for a in adlar
                                     if Path(a).suffix and a != "[Content_Types].xml"})

    def test_eklentinin_calisma_zamani_dosyalari_paketin_icindedir(self):
        # main ve katkı yolları ile extension.js'in yerel require'ları pakette olmalı.
        import importlib.util
        tanim = importlib.util.spec_from_file_location("vsix_uret", ARAC)
        modul = importlib.util.module_from_spec(tanim)
        tanim.loader.exec_module(modul)
        gereken = {self.paket["main"].removeprefix("./")}
        for dil in self.paket["contributes"]["languages"]:
            gereken.add(dil["configuration"].removeprefix("./"))
        for gramer in self.paket["contributes"]["grammars"]:
            gereken.add(gramer["path"].removeprefix("./"))
        import re
        for kaynak in ("extension.js", "istemci.js"):
            for yol in re.findall(r"""require\(["']\./([^"']+)["']\)""",
                                  (KAYNAK / kaynak).read_text(encoding="utf-8")):
                gereken.add(yol if yol.endswith(".js") else yol + ".js")
        self.assertLessEqual(gereken, set(modul.DOSYALAR))
        self.assertFalse(any(ad.startswith("test/") for ad in modul.DOSYALAR))

    def test_var_olan_klasorun_ustune_yazmaz(self):
        ilk, hedef = self.uret("a")
        self.assertEqual(ilk.returncode, 0, ilk.stderr)
        once = (hedef / self.ad).read_bytes()
        ikinci, _ = self.uret("a")
        self.assertNotEqual(ikinci.returncode, 0)
        self.assertEqual((hedef / self.ad).read_bytes(), once)


if __name__ == "__main__":
    unittest.main()
