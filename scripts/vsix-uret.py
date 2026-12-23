#!/usr/bin/env python3
"""K-541 (AUD-019): VS Code eklentisinin tekrarlanabilir VSIX paketini üretir.

  python3 scripts/vsix-uret.py --cikti <yeni-klasör>

Yalnız Python standart kitaplığı; npm ya da ağ gerekmez. Aynı kaynaktan her
koşuda bayt bayt aynı arşiv çıkar (sabit sıra, sabit zaman damgası, sabit
izinler). Yanına `<paket>.vsix.sha256` yazılır. Paket imzalı DEĞİLDİR;
kimliği bu özet ve üretildiği kaynak commit'idir.
"""

import argparse
import hashlib
import json
from pathlib import Path
import sys
from xml.sax.saxutils import escape, quoteattr
import zipfile

KOK = Path(__file__).resolve().parent.parent
KAYNAK = KOK / "editors" / "vscode"
# Pakete giren dosyalar açık listedir; testler ve geliştirme dosyaları girmez.
DOSYALAR = ("package.json", "extension.js", "istemci.js", "language-configuration.json",
            "syntaxes/dil.tmLanguage.json", "README.md")
ZAMAN = (1980, 1, 1, 0, 0, 0)
TURLER = {".json": "application/json", ".js": "application/javascript",
          ".md": "text/markdown", ".txt": "text/plain", ".vsixmanifest": "text/xml"}


def manifest(paket):
    kimlik = quoteattr(paket["name"])
    motor = quoteattr(paket["engines"]["vscode"])
    return f"""<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011" xmlns:d="http://schemas.microsoft.com/developer/vsx-schema-design/2011">
  <Metadata>
    <Identity Language="en-US" Id={kimlik} Version={quoteattr(paket["version"])} Publisher={quoteattr(paket["publisher"])}/>
    <DisplayName>{escape(paket["displayName"])}</DisplayName>
    <Description xml:space="preserve">{escape(paket["description"])}</Description>
    <Categories>{escape(",".join(paket.get("categories", [])))}</Categories>
    <GalleryFlags>Public</GalleryFlags>
    <Properties>
      <Property Id="Microsoft.VisualStudio.Code.Engine" Value={motor}/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionDependencies" Value=""/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionPack" Value=""/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionKind" Value="workspace"/>
      <Property Id="Microsoft.VisualStudio.Code.LocalizedLanguages" Value=""/>
    </Properties>
    <License>extension/LICENSE.txt</License>
  </Metadata>
  <Installation>
    <InstallationTarget Id="Microsoft.VisualStudio.Code"/>
  </Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.License" Path="extension/LICENSE.txt" Addressable="true"/>
  </Assets>
</PackageManifest>
"""


def icerik_turleri(adlar):
    uzantilar = sorted({Path(ad).suffix for ad in adlar if Path(ad).suffix})
    satirlar = "".join(f'<Default Extension={quoteattr(u)} ContentType={quoteattr(TURLER[u])}/>'
                       for u in uzantilar)
    return ('<?xml version="1.0" encoding="utf-8"?>\n'
            f'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">{satirlar}</Types>\n')


def girdiler():
    paket_ham = (KAYNAK / "package.json").read_bytes()
    paket = json.loads(paket_ham.decode("utf-8"))
    for alan in ("name", "publisher", "version", "displayName", "description"):
        if not isinstance(paket.get(alan), str) or not paket[alan]:
            raise SystemExit(f"package.json alanı eksik: {alan}")
    kayitlar = {"extension/" + ad: (KAYNAK / ad).read_bytes() for ad in DOSYALAR}
    kayitlar["extension/LICENSE.txt"] = (KOK / "LICENSE").read_bytes()
    kayitlar["extension.vsixmanifest"] = manifest(paket).encode("utf-8")
    kayitlar["[Content_Types].xml"] = icerik_turleri(kayitlar).encode("utf-8")
    return paket, kayitlar


def uret(cikti):
    paket, kayitlar = girdiler()
    ad = f"{paket['publisher']}.{paket['name']}-{paket['version']}.vsix"
    cikti.mkdir(parents=True, exist_ok=False)
    hedef = cikti / ad
    # Manifest ve içerik türleri önce; kalanlar ada göre sıralı.
    sira = ["extension.vsixmanifest", "[Content_Types].xml"]
    sira += sorted(k for k in kayitlar if k not in sira)
    with zipfile.ZipFile(hedef, "x", zipfile.ZIP_DEFLATED, compresslevel=9) as arsiv:
        for yol in sira:
            bilgi = zipfile.ZipInfo(yol, ZAMAN)
            bilgi.compress_type = zipfile.ZIP_DEFLATED
            bilgi.create_system = 3
            bilgi.external_attr = 0o100644 << 16
            arsiv.writestr(bilgi, kayitlar[yol], compresslevel=9)
    ozet = hashlib.sha256(hedef.read_bytes()).hexdigest()
    (cikti / (ad + ".sha256")).write_text(f"{ozet}  {ad}\n", encoding="utf-8")
    return hedef, ozet


def main():
    ayristirici = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ayristirici.add_argument("--cikti", type=Path, required=True, help="oluşturulacak yeni klasör")
    secenekler = ayristirici.parse_args()
    hedef, ozet = uret(secenekler.cikti)
    print(f"{hedef.name} sha256:{ozet}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
