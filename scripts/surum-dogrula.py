#!/usr/bin/env python3
"""K-540 (AUD-013): indirilen sürüm klasörünü tek adımda doğrular.

  python3 scripts/surum-dogrula.py <sürüm-klasörü> [--beklenen-sha SHA]
      [--beklenen-surum X.Y.Z] [--anahtar-dosyasi DOSYA]

Sıra: (1) `imza-dogrula.sh` ile sabit yayıncı anahtarının imzası ve ikili
özetleri; (2) `GIT_SHA`, `provenance.intoto.json` ve `sbom.spdx.json`
kayıtlarının imzalı ikili özetleriyle ve birbirleriyle tutarlılığı.

Sınır: imza yalnız `SHA256SUMS` dosyasını kapsar. Kaynak özeti, SBOM ve
provenance imzalı değildir; bu araç onların imzalı ikililere bağlandığını
gösterir, kaynağın o commit'ten derlendiğini kanıtlamaz.
"""

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

KOK = Path(__file__).resolve().parent.parent
TAVAN = 16 * 1024 * 1024
SHA40 = re.compile(r"[0-9a-f]{40}")
SHA64 = re.compile(r"[0-9a-f]{64}")


class Ret(Exception):
    pass


def iste(kosul, ileti):
    if not kosul:
        raise Ret(ileti)


def oku(yol):
    iste(yol.is_file() and not yol.is_symlink(), f"{yol.name} yok ya da normal dosya değil")
    iste(yol.stat().st_size <= TAVAN, f"{yol.name} {TAVAN} bayt tavanını aşıyor")
    return yol.read_bytes()


def json_oku(yol):
    try:
        return json.loads(oku(yol).decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        raise Ret(f"{yol.name} geçerli UTF-8 JSON değil") from None


def ozetler(klasor):
    tablo = {}
    for satir in oku(klasor / "SHA256SUMS").decode("utf-8").splitlines():
        ozet, ayrac, ad = satir.partition("  ")
        iste(ayrac and SHA64.fullmatch(ozet) and ad and "/" not in ad and ad not in tablo,
             "SHA256SUMS satırı geçersiz ya da yinelenen ad")
        tablo[ad] = ozet
    iste(tablo, "SHA256SUMS boş")
    return tablo


def provenance_denetle(belge, tablo, sha):
    iste(isinstance(belge, dict) and belge.get("_type") == "https://in-toto.io/Statement/v1"
         and belge.get("predicateType") == "https://slsa.dev/provenance/v1",
         "provenance in-toto v1 / SLSA v1 bildirimi değil")
    konular = belge.get("subject")
    iste(isinstance(konular, list) and all(isinstance(k, dict) for k in konular),
         "provenance konu listesi geçersiz")
    bulunan = {}
    for konu in konular:
        ad, ozet = konu.get("name"), (konu.get("digest") or {}).get("sha256")
        iste(isinstance(ad, str) and ad not in bulunan, "provenance konusu yinelenen ya da adsız")
        bulunan[ad] = ozet
    iste(bulunan == tablo, "provenance konuları imzalı SHA256SUMS ile aynı değil")
    try:
        tanim = belge["predicate"]["buildDefinition"]
        beyan = tanim["externalParameters"]["gitCommit"]
        cozulen = [b["digest"]["gitCommit"] for b in tanim["resolvedDependencies"]
                   if isinstance(b, dict) and "gitCommit" in b.get("digest", {})]
    except (KeyError, TypeError):
        raise Ret("provenance kaynak commit alanları eksik") from None
    iste(beyan == sha and cozulen and all(c == sha for c in cozulen),
         "provenance kaynak commit'i GIT_SHA ile aynı değil")


def sbom_denetle(belge, tablo, sha, surum):
    cizge = belge.get("@graph") if isinstance(belge, dict) else None
    iste(isinstance(cizge, list), "SBOM SPDX 3 JSON-LD çizgesi değil")
    dosyalar, paketler = {}, {}
    for oge in cizge:
        if not isinstance(oge, dict) or oge.get("name") not in tablo:
            continue
        if oge.get("type") == "software_File":
            hedef = dosyalar
        elif oge.get("type") == "software_Package":
            hedef = paketler
        else:
            continue
        iste(oge["name"] not in hedef, f"SBOM'da yinelenen kayıt: {oge['name']}")
        hedef[oge["name"]] = oge
    for ad, ozet in tablo.items():
        iste(ad in dosyalar, f"SBOM'da {ad} dosya kaydı yok")
        sbom_ozetleri = [h.get("hashValue") for h in dosyalar[ad].get("verifiedUsing", [])
                         if isinstance(h, dict) and h.get("algorithm") == "sha256"]
        iste(sbom_ozetleri == [ozet], f"SBOM'daki {ad} özeti imzalı özetle aynı değil")
    iste(paketler, "SBOM'da ikili paket kaydı yok")
    surumler = set()
    for ad, paket in paketler.items():
        iste(str(paket.get("software_downloadLocation", "")).endswith("@" + sha),
             f"SBOM'daki {ad} kaynak konumu GIT_SHA ile bitmiyor")
        surumler.add(paket.get("software_packageVersion"))
    iste(len(surumler) == 1 and isinstance(next(iter(surumler)), str),
         "SBOM paket sürümleri tek ve metin değil")
    bulunan = next(iter(surumler))
    iste(surum is None or bulunan == surum, f"SBOM sürümü {bulunan}, beklenen {surum}")
    return bulunan


def main():
    ayristirici = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ayristirici.add_argument("klasor", type=Path)
    ayristirici.add_argument("--beklenen-sha")
    ayristirici.add_argument("--beklenen-surum")
    ayristirici.add_argument("--anahtar-dosyasi")
    secenekler = ayristirici.parse_args()
    klasor = secenekler.klasor
    komut = ["bash", str(KOK / "scripts" / "imza-dogrula.sh"), str(klasor)]
    if secenekler.anahtar_dosyasi:
        komut += ["--anahtar-dosyasi", secenekler.anahtar_dosyasi]
    imza = subprocess.run(komut, capture_output=True, text=True, check=False)
    if imza.returncode != 0:
        sys.stderr.write(imza.stderr or imza.stdout)
        # 2: doğrulama aracı eksik; imza reddi değildir.
        return 2 if imza.returncode == 2 else 1
    try:
        iste(secenekler.beklenen_sha is None or SHA40.fullmatch(secenekler.beklenen_sha),
             "--beklenen-sha 40 küçük onaltılık hane olmalı")
        tablo = ozetler(klasor)
        sha = oku(klasor / "GIT_SHA").decode("ascii", "replace").strip()
        iste(SHA40.fullmatch(sha), "GIT_SHA 40 küçük onaltılık hane değil")
        iste(secenekler.beklenen_sha in (None, sha),
             f"GIT_SHA {sha}, beklenen {secenekler.beklenen_sha}")
        provenance_denetle(json_oku(klasor / "provenance.intoto.json"), tablo, sha)
        surum = sbom_denetle(json_oku(klasor / "sbom.spdx.json"), tablo, sha,
                             secenekler.beklenen_surum)
    except Ret as ret:
        print(f"RET: {ret}", file=sys.stderr)
        return 1
    sys.stdout.write(imza.stdout)
    print(f"Sürüm {surum}, kaynak {sha}: {len(tablo)} ikili, SBOM ve provenance "
          "imzalı özetlerle tutarlı.")
    print("Not: imza yalnız SHA256SUMS'u kapsar; kaynak özeti, SBOM ve provenance imzalı değildir.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
