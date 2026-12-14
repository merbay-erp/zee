#!/usr/bin/env python3
"""K-478. P29 cihaz denemesi için kişisel veri içermeyen inceleme kaydı."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import runpy
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"
LSP = runpy.run_path(str(SCRIPTS / "calisma-ortami-denetle.py"))
MAC = "aarch64-apple-darwin"
WINDOWS = "x86_64-pc-windows-msvc"
MAC_PATH = "/usr/bin:/bin:/usr/sbin:/sbin"
WINDOWS_PATH = r"%SystemRoot%\System32;%SystemRoot%"


def require(ok, why):
    if not ok:
        raise ValueError(why)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def run(command, env, cwd, data=b""):
    proc = subprocess.run(command, cwd=cwd, env=env, input=data, capture_output=True, timeout=90)
    require(proc.returncode == 0, f"{Path(command[0]).name} çıkışı {proc.returncode}")
    return proc.stdout


def clean_env(home, tmp):
    home.mkdir()
    tmp.mkdir()
    env = {"HOME": str(home), "TMPDIR": str(tmp), "LANG": "en_US.UTF-8", "PATH": MAC_PATH}
    if os.name == "nt":
        system = os.environ["SystemRoot"]
        env.update(SystemRoot=system, WINDIR=system, USERPROFILE=str(home),
                   TEMP=str(tmp), TMP=str(tmp), LOCALAPPDATA=str(home / "AppData/Local"),
                   APPDATA=str(home / "AppData/Roaming"),
                   PATH=WINDOWS_PATH.replace("%SystemRoot%", system))
    for tool in ("cargo", "rustc", "rustup", "brew"):
        require(not shutil.which(tool, path=env["PATH"]), f"Temiz PATH içinde {tool} var")
    return env


def powershell(env):
    exe = Path(env["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    return [exe, "-NoProfile", "-NonInteractive"]


def windows_version(facts):
    # Donanım bilgisi yalnız yerel elemede kullanılır. Model ve üretici saklanmaz.
    require(facts["hypervisor"] is False and facts["desktop"] is True
            and facts["architecture"] == 9, "Fiziksel Windows x64 istemcisi doğrulanamadı")
    for name in ("manufacturer", "model"):
        value = facts[name]
        require(isinstance(value, str) and value.strip()
                and not re.search(r"virtual|vmware|hyper-v|vbox|qemu|kvm|xen|parallels|bochs|"
                                  r"bhyve|amazon|google|openstack|unknown|default string|to be filled",
                                  value, re.I), "Sanal veya tanımsız cihaz")
    require(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+", facts["version"]),
            "Windows sürümü ve güncelleme numarası eksik")
    return facts["version"]


def device(env, cwd):
    require(not any(os.environ.get(k) for k in ("CI", "GITHUB_ACTIONS", "TF_BUILD",
                                                "CONTAINER_SANDBOX_MOUNT_POINT")),
            "CI veya kapsayıcıdan P29 kaydı alınamaz")
    if sys.platform == "darwin" and platform.machine() == "arm64":
        def read(*cmd):
            return run(cmd, env, cwd).decode("ascii").strip()
        require(read("/usr/sbin/sysctl", "-n", "kern.hv_vmm_present") == "0"
                and read("/usr/sbin/sysctl", "-n", "hw.model").startswith("Mac"),
                "Fiziksel Mac doğrulanamadı")
        version = read("/usr/bin/sw_vers", "-productVersion")
        build = read("/usr/bin/sw_vers", "-buildVersion")
        require(re.fullmatch(r"[0-9.]+", version) and re.fullmatch(r"[0-9A-Za-z]+", build),
                "macOS sürümü veya build geçersiz")
        return MAC, f"{version} ({build})"
    require(sys.platform == "win32" and sys.maxsize > 2**32, "Yerel 64 bit Windows veya arm64 Mac gerekir")
    query = r"""
$ErrorActionPreference = 'Stop'
$c = Get-CimInstance Win32_ComputerSystem -Property Manufacturer,Model,HypervisorPresent
$o = Get-CimInstance Win32_OperatingSystem -Property Version,ProductType
$p = Get-CimInstance Win32_Processor -Property Architecture | Select-Object -First 1
$u = Get-ItemPropertyValue 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' UBR
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
@{ manufacturer=$c.Manufacturer; model=$c.Model; hypervisor=$c.HypervisorPresent
   desktop=($o.ProductType -eq 1); architecture=$p.Architecture
   version=($o.Version + '.' + $u) } | ConvertTo-Json -Compress
"""
    facts = json.loads(run(powershell(env) + ["-Command", query], env, cwd))
    return WINDOWS, windows_version(facts)


def verify_signature(package, sums, openssl, env, cwd):
    key = dict(line.split() for line in (ROOT / "docs/yayinci-anahtari-v1.txt").read_text(
        encoding="utf-8").splitlines() if line and not line.startswith("#"))
    sig = json.loads((package / "SHA256SUMS.zee-imza").read_bytes())
    require(sig["sema"] == "zee-surum-imza-v1" and sig["dosya"] == "SHA256SUMS"
            and sig["acik_anahtar"] == key["acik"] and sig["anahtar_kimligi"] == key["kimlik"]
            and sig["sha256"] == sha256(sums) and re.fullmatch("[0-9a-f]{128}", sig["ed25519"]),
            "İmza, özet veya yayıncı anahtarı uyuşmuyor")
    require(openssl.is_absolute() and openssl.is_file()
            and re.match(rb"OpenSSL ([3-9]|[1-9][0-9]+)\.", run([openssl, "version"], env, cwd)),
            "Güvenilir OpenSSL 3+ tam yolu gerekir")
    # scripts/imza-dogrula.sh ile aynı RFC 8410 anahtarı ve alan ayrımı.
    (cwd / "pub.der").write_bytes(bytes.fromhex("302a300506032b6570032100" + key["acik"]))
    (cwd / "sig").write_bytes(bytes.fromhex(sig["ed25519"]))
    (cwd / "payload").write_bytes(b"zee-surum-v1\0" + sums)
    run([openssl, "pkeyutl", "-verify", "-pubin", "-inkey", "pub.der", "-keyform", "DER",
         "-rawin", "-in", "payload", "-sigfile", "sig"], env, cwd)
    return key["kimlik"]


def verify(package, sha, target, openssl, env, cwd):
    require(target in (WINDOWS, MAC), "Desteklenmeyen platform")
    require(not openssl.resolve().is_relative_to(package.resolve()),
            "OpenSSL artefakt dizininin dışından seçilmeli")
    suffix = ".exe" if target == WINDOWS else ""
    names = ["dil" + suffix, "dillsp" + suffix]
    files = names + ["GIT_SHA", "SHA256SUMS", "SHA256SUMS.zee-imza", "provenance.intoto.json"]
    for name in files:
        path = package / name
        require(path.is_file() and not path.is_symlink(), f"Paket dosyası eksik veya bağlantı ({name})")
    if target == MAC:
        for path in [package] + [package / name for name in files]:
            attrs = run(["/usr/bin/xattr", path], env, cwd)
            require(b"com.apple.quarantine" not in attrs.splitlines(), "Karantinalı paketle işlem durdu")
    require(re.fullmatch("[0-9a-f]{40}", sha) and
            (package / "GIT_SHA").read_text(encoding="ascii").strip() == sha, "GIT_SHA uyuşmuyor")
    hashes = {name: sha256((package / name).read_bytes()) for name in names}
    sums = (package / "SHA256SUMS").read_bytes()
    require(sums == "".join(f"{digest}  {name}\n" for name, digest in hashes.items()).encode("ascii"),
            "Paket SHA256SUMS uyuşmuyor")
    publisher = verify_signature(package, sums, openssl, env, cwd)
    raw = (package / "provenance.intoto.json").read_bytes()
    doc = json.loads(raw)
    pred = doc["predicate"]
    args = pred["buildDefinition"]["externalParameters"]
    require(doc["_type"] == "https://in-toto.io/Statement/v1"
            and doc["predicateType"] == "https://slsa.dev/provenance/v1"
            and doc["subject"] == [{"name": n, "digest": {"sha256": h}} for n, h in hashes.items()]
            and args["gitCommit"] == args["buildEnvironment"]["gitCommit"] == sha
            and args["platform"] == target and pred["zeeTekrarUretim"]["ikiTemizKlonEsit"] is True
            and (target != WINDOWS or args["crtLinkage"] == "static"),
            "Provenance kayıtları uyuşmuyor")
    return {"git_sha": sha, "sha256": hashes, "yayinci": publisher,
            "sha256sums": sha256(sums), "provenance_sha256": sha256(raw), "surum": args["surum"]}


def check_lsp(replies, uri, build):
    require([c.get("id") for c in replies if "id" in c] == [1, 2]
            and all("error" not in c for c in replies), "LSP yanıt sırası veya hata")
    start, end = [i for i, c in enumerate(replies) if "id" in c]
    init = replies[start]["result"]
    require(isinstance(init["capabilities"], dict) and init["capabilities"]
            and init["serverInfo"]["zeeBuild"] == build and replies[end]["result"] is None,
            "LSP yetenek, derleme veya kapanış yanıtı geçersiz")
    positions = [i for i, c in enumerate(replies)
                 if c.get("method") == "textDocument/publishDiagnostics"]
    require(len(positions) == 1 and start < positions[0] < end,
            "Tek tanı bildirimi initialize ve shutdown yanıtları arasında olmalı")
    params = replies[positions[0]]["params"]
    require(params["uri"] == uri and [d.get("code") for d in params["diagnostics"]] == ["A001"],
            "didOpen için A001 tanısı alınmadı")


def exercise(env, cwd, installed, receipt):
    cli, lsp = installed
    build = json.loads(run([cli, "sürüm", "--json"], env, cwd))
    require(build["schema"] == "zee-build-v1" and build["source_sha"] == receipt["git_sha"]
            and build["dirty"] is False and build["version"] == receipt["surum"]
            and re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[a-z0-9.]+)?", build["version"]),
            "CLI derleme kaydı kaynakla eşleşmiyor")
    example = cwd / "merhaba.dil"
    example.write_bytes((ROOT / "merhaba.dil").read_bytes())
    out = run([cli, "çalıştır", example], env, cwd).decode("utf-8")
    require(out == "Dünyaya merhaba\n", "Program çıktısı farklı")
    uri = (cwd / "tani.dil").as_uri()
    docs = {"uri": uri, "languageId": "dil", "version": 1, "text": "bilinmeyeni yaz\n"}
    requests = [
        {"id": 1, "method": "initialize",
         "params": {"processId": None, "rootUri": None, "capabilities": {}}},
        {"method": "initialized", "params": {}},
        {"method": "textDocument/didOpen", "params": {"textDocument": docs}},
        {"id": 2, "method": "shutdown"},
        {"method": "exit"},
    ]
    data = b"".join(LSP["lsp_cerceve"]({"jsonrpc": "2.0", **r}) for r in requests)
    check_lsp(LSP["lsp_cevaplari"](run([lsp], env, cwd, data)), uri, build)
    return {"program": out, "didOpen": "A001", "lsp_cli_ayni_derleme": True}


def check_install(manifest, installed, receipt):
    rows = ["# zee-kurulum-1", "# dosya\tsha256\tkaynak_git_sha"]
    for path in installed:
        digest = receipt["sha256"][path.name]
        require(not path.is_symlink() and digest == sha256(path.read_bytes()),
                "Kurulu ikili önceden doğrulanan SHA-256 ile eşleşmiyor")
        rows.append(f"{path}\t{digest}\t{receipt['git_sha']}")
    require(not manifest.is_symlink() and manifest.read_bytes() == ("\n".join(rows) + "\n").encode(),
            "Kurulum manifesti farklı")


def install_test(package, receipt, target, env, cwd):
    dest, state = cwd / "bin", cwd / "veri"
    manifest = state / "kurulum-v1.tsv"
    installed = [dest / name for name in receipt["sha256"]]
    if target == WINDOWS:
        cmd = powershell(env) + ["-File"]
        install = cmd + [SCRIPTS / "kur.ps1", "-Artefakt", package, "-Hedef", dest, "-Veri", state]
        remove = cmd + [SCRIPTS / "kaldir.ps1", "-Veri", state]
    else:
        install = ["/bin/bash", SCRIPTS / "kur.sh", "--artefakt", package, "--hedef", dest, "--veri", state]
        remove = ["/bin/bash", SCRIPTS / "kaldir.sh", "--veri", state]
    run(install, env, cwd)
    check_install(manifest, installed, receipt)
    try:
        result = exercise(env, cwd, installed, receipt)
    finally:
        check_install(manifest, installed, receipt)
        run(remove, env, cwd)
        require(not any(os.path.lexists(p) for p in [manifest, *installed]),
                "Kurulu ikili veya manifest kaldı")
    return result


def test_device(package, sha, openssl):
    with tempfile.TemporaryDirectory(prefix="zee-p29-") as folder:
        root = Path(folder).resolve()
        preflight = clean_env(root / "pre-home", root / "pre-tmp")
        target, version = device(preflight, root)
        receipt = verify(package, sha, target, openssl, preflight, root)
        work = root / "test"
        work.mkdir()
        env = clean_env(work / "home", work / "tmp")
        result = install_test(package, receipt, target, env, work)
    return {"sema": "zee-p29-cihaz-v1", "durum": "sahip-incelemesi-gerekli",
            "utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
            "platform": target, "os": version, "sanal_belirtisi": False,
            "path": MAC_PATH if target == MAC else WINDOWS_PATH,
            "baslangic_ev_ve_gecici_dizin_bos": True, "rust_ve_brew_path": False,
            "paket": receipt, **result, "kaldirma_sonrasi_ikili_ve_manifest_yok": True,
            "cikis": dict.fromkeys(["imza", "kur", "surum", "program", "dillsp", "kaldir"], 0)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artefakt", type=Path, required=True)
    parser.add_argument("--sha", required=True, help="Sürümden bağımsız olarak doğrulanmış kaynak SHA")
    parser.add_argument("--openssl", type=Path, required=True, help="Güvenilir OpenSSL 3+ tam yolu")
    parser.add_argument("--rapor", type=Path, required=True)
    args = parser.parse_args()
    require(not os.path.lexists(args.rapor), "Rapor hedefi zaten var")
    result = test_device(args.artefakt.resolve(strict=True), args.sha, args.openssl)
    with args.rapor.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(result, out, indent=2, ensure_ascii=False)
        out.write("\n")
    print("P29 denemesi geçti. Fiziksel cihaz ve temiz ortam için sahip incelemesi gerekir.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, IndexError, AttributeError, OSError,
            subprocess.SubprocessError) as error:
        sys.exit("P29 reddedildi. " + (str(error) if type(error) is ValueError else type(error).__name__))
