#!/usr/bin/env python3
"""K-192: kurulu release ikililerinin sistem bağımlılığı ve Rust'sız PATH provası.

Yalnız Python standart kütüphanesi. Rapor, temiz makine/minimum OS kanıtı değildir.
Windows araç bulma: https://github.com/microsoft/vswhere/wiki/Find-VC
DLL listesi: https://learn.microsoft.com/en-us/cpp/build/reference/dependents
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile


def calistir(komut, *, ortam=None, girdi=None):
    sonuc = subprocess.run(komut, input=girdi, env=ortam, capture_output=True, timeout=30)
    if sonuc.returncode != 0:
        raise ValueError(f"Komut başarısız ({sonuc.returncode}): {komut[0]}: "
                         + sonuc.stderr.decode("utf-8", errors="replace")[:2000])
    return sonuc.stdout


def windows_dumpbin():
    bulunan = shutil.which("dumpbin")
    if bulunan:
        return Path(bulunan)
    programlar = os.environ.get("ProgramFiles(x86)")
    if not programlar:
        raise ValueError("Windows VC araçlarını bulmak için ProgramFiles(x86) yok")
    vswhere = Path(programlar) / "Microsoft Visual Studio/Installer/vswhere.exe"
    kurulum = calistir([str(vswhere), "-latest", "-products", "*", "-requires",
                       "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                       "-property", "installationPath"]).decode("utf-8-sig").strip()
    if not kurulum:
        raise ValueError("MSVC kurulumu bulunamadı")
    kok = Path(kurulum)
    surum = (kok / "VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt").read_text(encoding="utf-8-sig").strip()
    yol = kok / "VC/Tools/MSVC" / surum / "bin/Hostx64/x64/dumpbin.exe"
    if not yol.is_file():
        raise ValueError(f"dumpbin bulunamadı: {yol}")
    return yol


def bagimliliklar(ikili):
    ortam = dict(os.environ, LC_ALL="C", LANG="C")
    if sys.platform == "darwin":
        komut = ["/usr/bin/otool", "-L", str(ikili)]
        metin = calistir(komut, ortam=ortam).decode("utf-8")
        adlar = [satir.strip().split(" (compatibility version", 1)[0]
                 for satir in metin.splitlines()[1:] if satir.strip()]
        baslik = calistir(["/usr/bin/otool", "-l", str(ikili)], ortam=ortam).decode("utf-8")
        abi = [satir.strip() for satir in baslik.splitlines()
               if re.match(r"\s*(cmd LC_(BUILD_VERSION|VERSION_MIN_MACOSX)|minos |sdk |version )", satir)]
    elif sys.platform.startswith("linux"):
        arac = shutil.which("readelf")
        if not arac:
            raise ValueError("ELF bağımlılık denetimi için readelf gerekli")
        komut = [arac, "-d", str(ikili)]
        metin = calistir(komut, ortam=ortam).decode("utf-8")
        adlar = re.findall(r"\(NEEDED\).*\[([^\]]+)\]", metin)
        baslik = calistir([arac, "--version-info", str(ikili)], ortam=ortam).decode("utf-8")
        abi = sorted(set(re.findall(r"GLIBC(?:XX)?_[0-9.]+", baslik)))
    elif sys.platform == "win32":
        arac = str(windows_dumpbin())
        komut = [arac, "/DEPENDENTS", str(ikili)]
        metin = calistir(komut, ortam=ortam).decode("utf-8", errors="replace")
        adlar = [satir.strip() for satir in metin.splitlines()
                 if re.fullmatch(r"\s*[^\s]+\.dll\s*", satir, flags=re.IGNORECASE)]
        baslik = calistir([arac, "/HEADERS", str(ikili)], ortam=ortam).decode("utf-8", errors="replace")
        abi = [satir.strip() for satir in baslik.splitlines()
               if any(anahtar in satir.lower() for anahtar in ("version", "machine", "time date stamp", "reproducible"))]
    else:
        raise ValueError(f"Desteklenmeyen platform: {sys.platform}")
    if not adlar:
        raise ValueError(f"Doğrudan sistem bağımlılığı okunamadı: {ikili.name}")
    return {"arac": komut[0], "dogrudan": sorted(set(adlar)), "abi_basliklari": abi,
            "ham_arac_ciktisi": metin}


def rustsiz_ortam():
    ortam = dict(os.environ)
    if sys.platform == "win32":
        kok = Path(os.environ["SystemRoot"])
        yollar = [str(kok / "System32"), str(kok)]
    else:
        yollar = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"]
    ortam["PATH"] = os.pathsep.join(yollar)
    for arac in ("rustc", "cargo", "rustup"):
        if shutil.which(arac, path=ortam["PATH"]):
            raise ValueError(f"Yalıtılmış PATH hâlâ {arac} içeriyor")
    return ortam


def lsp_cerceve(mesaj):
    govde = json.dumps(mesaj, ensure_ascii=False).encode("utf-8")
    return f"Content-Length: {len(govde)}\r\n\r\n".encode("ascii") + govde


def tekil_nesne(alanlar):
    nesne = dict(alanlar)
    if len(nesne) != len(alanlar):
        raise ValueError("Yinelenen JSON alanı")
    return nesne


def lsp_cevaplari(cikti):
    cevaplar = []
    while cikti:
        baslik, ayrac, kalan = cikti.partition(b"\r\n\r\n")
        # dillsp her yanıt için tek bir Content-Length başlığı üretir.
        es = re.fullmatch(rb"Content-Length: ([0-9]+)", baslik)
        if not ayrac or not es:
            raise ValueError("LSP yanıt başlığı geçersiz")
        uzunluk = int(es[1])
        if not 0 < uzunluk <= min(8 * 1024 * 1024, len(kalan)):
            raise ValueError("LSP yanıt gövdesi eksik veya aşırı büyük")
        cevap = json.loads(kalan[:uzunluk].decode("utf-8"), object_pairs_hook=tekil_nesne)
        if not isinstance(cevap, dict) or cevap.get("jsonrpc") != "2.0":
            raise ValueError("LSP yanıtı JSON-RPC nesnesi olmalı")
        if "id" in cevap and type(cevap["id"]) is not int:
            raise ValueError("LSP prova yanıt kimliği gönderilen tam sayı türünde olmalı")
        cevaplar.append(cevap)
        cikti = kalan[uzunluk:]
    return cevaplar


def derleme_kimligi(cikti, sha, surum):
    """K-496. Kurulu CLI, paketin kaynak kimliğini ve sürümünü taşımalı."""
    kayit = json.loads(cikti.decode("utf-8"), object_pairs_hook=tekil_nesne)
    if (not isinstance(kayit, dict) or kayit.get("schema") != "zee-build-v1"
            or kayit.get("source_sha") != sha or not re.fullmatch("[0-9a-f]{40}", sha)
            or kayit.get("dirty") is not False or kayit.get("version") != surum
            or not isinstance(surum, str)
            or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[a-z0-9.]+)?", surum)
            or kayit.get("channel") not in ("development", "beta", "nightly", "stable")
            or not isinstance(kayit.get("source_date"), str)
            or not re.fullmatch("[0-9]{4}-[0-9]{2}-[0-9]{2}", kayit["source_date"])):
        raise ValueError("CLI derleme kaydı kaynakla eşleşmiyor")
    datetime.strptime(kayit["source_date"], "%Y-%m-%d")
    return kayit


def lsp_provasi(dizin, derleme, gonder):
    """K-496. Cihaz ve CI tatbikatları aynı istekleri ve aynı yanıtları kullanır."""
    uri = (dizin / "tani.dil").as_uri()
    belge = {"uri": uri, "languageId": "dil", "version": 1, "text": "bilinmeyeni yaz\n"}
    istekler = [
        {"id": 1, "method": "initialize",
         "params": {"processId": None, "rootUri": None, "capabilities": {}}},
        {"method": "initialized", "params": {}},
        {"method": "textDocument/didOpen", "params": {"textDocument": belge}},
        {"id": 2, "method": "shutdown"},
        {"method": "exit"},
    ]
    girdi = b"".join(lsp_cerceve({"jsonrpc": "2.0", **istek}) for istek in istekler)
    cevaplar = lsp_cevaplari(gonder(girdi))
    if len(cevaplar) != 3:
        raise ValueError("LSP açılış, tanı ve kapanış için üç ileti vermeli")
    ilk, tani, son = cevaplar
    if (set(ilk) != {"jsonrpc", "id", "result"} or ilk["id"] != 1
            or son != {"jsonrpc": "2.0", "id": 2, "result": None}):
        raise ValueError("LSP açılış veya kapanış yanıtı geçersiz")
    yanit = ilk["result"]
    if (not isinstance(yanit, dict) or not isinstance(yanit.get("capabilities"), dict)
            or not yanit["capabilities"] or not isinstance(yanit.get("serverInfo"), dict)):
        raise ValueError("LSP yetenekleri veya sunucu kaydı eksik")
    sunucu = yanit["serverInfo"]
    if (sunucu.get("name") != "dillsp" or sunucu.get("version") != derleme["version"]
            or sunucu.get("zeeBuild") != derleme or sunucu["zeeBuild"]["dirty"] is not False):
        raise ValueError("LSP ve CLI derleme kayıtları farklı")
    params = tani.get("params")
    if (set(tani) != {"jsonrpc", "method", "params"}
            or tani["method"] != "textDocument/publishDiagnostics"
            or not isinstance(params, dict) or params.get("uri") != uri
            or not isinstance(params.get("diagnostics"), list) or len(params["diagnostics"]) != 1
            or not isinstance(params["diagnostics"][0], dict)
            or params["diagnostics"][0].get("code") != "A001"):
        raise ValueError("didOpen için aynı URI'de tek A001 tanısı bekleniyor")
    return {"didOpen": "A001", "lsp_cli_ayni_derleme": True}


def prova(dil, dillsp, sha, surum):
    ortam = rustsiz_ortam()
    derleme = derleme_kimligi(calistir([str(dil), "sürüm", "--json"], ortam=ortam), sha, surum)
    metin = calistir([str(dil), "sürüm"], ortam=ortam).decode("utf-8").strip()
    if not metin.startswith(f"dil {surum} "):
        raise ValueError("dil sürüm çıktısı geçersiz")
    with tempfile.TemporaryDirectory(prefix="zee-rustsiz-") as gecici:
        dizin = Path(gecici).resolve()
        kaynak = dizin / "merhaba.dil"
        kaynak.write_text('"Dünyaya merhaba" yaz\n', encoding="utf-8")
        cikti = calistir([str(dil), "çalıştır", str(kaynak)], ortam=ortam)
        if cikti != "Dünyaya merhaba\n".encode("utf-8"):
            raise ValueError("Rust'sız PATH program çıktısı farklı")
        lsp = lsp_provasi(dizin, derleme, lambda veri: calistir([str(dillsp)], ortam=ortam, girdi=veri))
    return {"path": ortam["PATH"], "rust_araclari": "yok", "surum": metin,
            "program_ciktisi": cikti.decode("utf-8"), "program_exit": 0,
            "lsp_initialize_shutdown_exit": "gecti", "derleme": derleme, **lsp}


def statik_crt_denetle(ikililer):
    """Statik CRT sözü sistem DLL'lerini yasaklamaz; CRT importunu reddeder."""
    for ad, kayit in ikililer.items():
        for kitaplik in kayit["dogrudan"]:
            kucuk = kitaplik.lower()
            if (kucuk.startswith(("vcruntime", "msvcp", "api-ms-win-crt-"))
                    or kucuk in ("ucrtbase.dll", "msvcrt.dll")):
                raise ValueError(f"Statik CRT profilinde dinamik CRT bağımlılığı: {ad}: {kitaplik}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artefakt", type=Path, required=True)
    parser.add_argument("--kurulu", type=Path, required=True)
    parser.add_argument("--rapor", type=Path, required=True)
    parser.add_argument("--beklenen-sha", required=True)
    args = parser.parse_args()
    rapor = {"sema": "zee-calisma-ortami-1", "sonuc": "kaldi",
             "tarih_utc": datetime.now(timezone.utc).isoformat(),
             "os": platform.platform(), "mimari": platform.machine(),
             "python": platform.python_version(), "ikililer": {},
             "sinir": "Rust araçları PATH dışında; temiz makine/minimum OS/SDK provenance kanıtı değildir."}
    try:
        if sys.platform.startswith("linux"):
            dagitim = platform.freedesktop_os_release()
            rapor["dagitim"] = {"id": dagitim["ID"], "surum": dagitim.get("VERSION_ID", "")}
        sha = (args.artefakt / "GIT_SHA").read_text(encoding="ascii").strip()
        if not re.fullmatch(r"[0-9a-f]{40}", sha):
            raise ValueError("GIT_SHA exact 40 küçük hex olmalı")
        if sha != args.beklenen_sha:
            raise ValueError("Artefakt GIT_SHA beklenen kaynak commit'iyle uyuşmuyor")
        rapor["git_sha"] = sha
        ozetler = {}
        for satir in (args.artefakt / "SHA256SUMS").read_text(encoding="ascii").splitlines():
            ozet, ad = satir.split("  ", 1)
            if ad in ozetler or not re.fullmatch(r"[0-9a-f]{64}", ozet):
                raise ValueError("SHA256SUMS özeti veya tekilliği geçersiz")
            ozetler[ad] = ozet
        uzanti = ".exe" if sys.platform == "win32" else ""
        ikililer = [args.kurulu.resolve() / (ad + uzanti) for ad in ("dil", "dillsp")]
        for ikili in ikililer:
            ozet = hashlib.sha256(ikili.read_bytes()).hexdigest()
            if ozetler.get(ikili.name) != ozet:
                raise ValueError(f"Kurulu ikili artefakt özetiyle uyuşmuyor: {ikili.name}")
            rapor["ikililer"][ikili.name] = {"sha256": ozet, **bagimliliklar(ikili)}
        provenance_yolu = args.artefakt / "provenance.intoto.json"
        provenance = json.loads(provenance_yolu.read_text(encoding="utf-8"), object_pairs_hook=tekil_nesne)
        parametreler = provenance["predicate"]["buildDefinition"]["externalParameters"]
        if parametreler["gitCommit"] != sha:
            raise ValueError("Provenance kaynağı GIT_SHA ile uyuşmuyor")
        if sys.platform == "win32" and parametreler["crtLinkage"] == "static":
            statik_crt_denetle(rapor["ikililer"])
            rapor["crt_sozlesmesi"] = "statik-crt-import-yok"
        rapor["prova"] = prova(*ikililer, sha, parametreler["surum"])
        rapor["sonuc"] = "gecti"
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as hata:
        rapor["hata"] = str(hata)[:4000]
    args.rapor.parent.mkdir(parents=True, exist_ok=True)
    args.rapor.write_text(json.dumps(rapor, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    # CI stdout Windows kod sayfasından bağımsızdır; ayrıntılı rapor UTF-8 kalır.
    print(f"calisma-ortami: {rapor['sonuc']}")
    return 0 if rapor["sonuc"] == "gecti" else 1


if __name__ == "__main__":
    sys.exit(main())
