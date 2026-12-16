#!/usr/bin/env python3
"""P29 imzalı paket denemesi. Hedef seçilmezse fiziksel cihaz denetimi yapılır."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re
import runpy
import shutil
import stat
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"
KABUL = runpy.run_path(str(SCRIPTS / "p29-kabul.py"))
LSP = KABUL["LSP"]
MAC = KABUL["HEDEFLER"]["macos-arm64"][1]
WINDOWS = KABUL["HEDEFLER"]["windows-x86_64"][1]
LINUX = KABUL["HEDEFLER"]["linux-x86_64"][1]
UNIX_PATH = KABUL["UNIX_PATH"]
WINDOWS_PATH = KABUL["WINDOWS_PATH"]
require = KABUL["iste"]
sha256 = KABUL["ozet"]


def run(command, env, cwd, data=b"", *, stage=None):
    # Yalnız sabit aşama ve araç adı. Alt süreç akışlarında kişisel yollar olabilir.
    name = Path(command[0]).name
    label = f"{stage} ({name})" if stage else name
    try:
        proc = subprocess.run(command, cwd=cwd, env=env, input=data, capture_output=True, timeout=90)
    except subprocess.TimeoutExpired:
        raise ValueError(f"{label} zaman aşımı") from None
    except OSError:
        raise ValueError(f"{label} başlatılamadı") from None
    require(proc.returncode == 0, f"{label} çıkışı {proc.returncode}")
    return proc.stdout


def clean_env(home, tmp):
    home.mkdir()
    tmp.mkdir()
    env = {"HOME": str(home), "TMPDIR": str(tmp), "LANG": "en_US.UTF-8", "PATH": UNIX_PATH}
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


def windows_10_version(facts):
    fields = {"productType", "architecture", "version", "ubr", "displayVersion"}
    require(type(facts) is dict and set(facts) == fields, "Windows 10 sürüm alanları geçersiz")
    require(type(facts["productType"]) is int and facts["productType"] == 1
            and type(facts["architecture"]) is int and facts["architecture"] == 9,
            "Windows 10 x64 masaüstü istemcisi gerekli")
    require(facts["version"] == "10.0.19045" and facts["displayVersion"] == "22H2"
            and type(facts["ubr"]) is int and 0 <= facts["ubr"] <= 0xffffffff,
            "Windows 10 22H2 sürümü veya UBR doğrulanamadı")
    return f'10.0.19045.{facts["ubr"]}'


def device(env, cwd, *, profile=None):
    require(not any(os.environ.get(k) for k in ("CI", "GITHUB_ACTIONS", "TF_BUILD",
                                                "CONTAINER_SANDBOX_MOUNT_POINT", "DOTNET_RUNNING_IN_CONTAINER")),
            "CI veya kapsayıcıdan P29 kaydı alınamaz")
    if profile == "windows-10-22h2":
        require(sys.platform == "win32" and sys.maxsize > 2**32, "64 bit Windows Python gerekli")
        # Bu kipte donanım veya sanallaştırma bilgileri istenmez.
        query = r"""
$ErrorActionPreference = 'Stop'
$o = Get-CimInstance Win32_OperatingSystem -Property Version,ProductType
$a = Get-CimInstance Win32_Processor -Property Architecture | Select-Object -ExpandProperty Architecture -Unique
$key = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
$u = Get-ItemPropertyValue -LiteralPath $key -Name UBR
$d = Get-ItemPropertyValue -LiteralPath $key -Name DisplayVersion
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
@{ version=$o.Version; productType=$o.ProductType; architecture=$a
   ubr=$u; displayVersion=$d } | ConvertTo-Json -Compress
"""
        data = run(powershell(env) + ["-Command", query], env, cwd, stage="Windows sürüm sorgusu")
        return WINDOWS, windows_10_version(json.loads(data, object_pairs_hook=LSP["tekil_nesne"]))
    if profile == "ubuntu-24-04":
        require(sys.platform == "linux" and platform.machine() == "x86_64", "Ubuntu x86_64 gerekli")
        info = platform.freedesktop_os_release()
        libc = os.confstr("CS_GNU_LIBC_VERSION")
        require(info["ID"] == "ubuntu" and info["VERSION_ID"] == "24.04"
                and libc == "glibc 2.39", "Ubuntu 24.04 ve glibc 2.39 gerekli")
        # Yalnız sayısal çekirdek sürümünü yaz. Özel derleme adlarını kaydetme.
        kernel = re.match(r"[0-9]+[.][0-9]+[.][0-9]+(?:-[0-9]+)?", platform.release())
        require(kernel, "Linux çekirdek sürümü okunamadı")
        return LINUX, f"Ubuntu 24.04 / Linux {kernel[0]} / {libc}"
    if profile == "macos-15":
        require(sys.platform == "darwin" and platform.machine() == "arm64", "macOS arm64 gerekli")
        version = run(["/usr/bin/sw_vers", "-productVersion"], env, cwd).decode("ascii").strip()
        require(re.fullmatch(r"15[.][0-9]+(?:[.][0-9]+)?", version), "macOS 15 gerekli")
        return MAC, version
    require(profile is None, "Tanınmayan sistem")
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
    facts = json.loads(run(powershell(env) + ["-Command", query], env, cwd, stage="Windows sürüm sorgusu"))
    return WINDOWS, windows_version(facts)


def verify_signature(package, sums, openssl, env, cwd):
    key, sig = KABUL["imza_bilgisi"]((package / "SHA256SUMS.zee-imza").read_bytes(), sums)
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
    require(target in (WINDOWS, MAC, LINUX), "Desteklenmeyen platform")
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
    doc = json.loads(raw, object_pairs_hook=LSP["tekil_nesne"])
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


def exercise(env, cwd, installed, receipt):
    cli, lsp = installed
    build = LSP["derleme_kimligi"](run([cli, "sürüm", "--json"], env, cwd),
                                   receipt["git_sha"], receipt["surum"])
    example = cwd / "merhaba.dil"
    example.write_bytes((ROOT / "merhaba.dil").read_bytes())
    out = run([cli, "çalıştır", example], env, cwd).decode("utf-8")
    require(out == "Dünyaya merhaba\n", "Program çıktısı farklı")
    result = LSP["lsp_provasi"](cwd, build, lambda data: run([lsp], env, cwd, data))
    fields = ("schema", "version", "source_sha", "source_date", "channel", "dirty")
    return {"program": out, "derleme": {k: build[k] for k in fields}, **result}


def check_install(manifest, installed, receipt):
    rows = ["# zee-kurulum-1", "# dosya\tsha256\tkaynak_git_sha"]
    for path in installed:
        digest = receipt["sha256"][path.name]
        require(not path.is_symlink() and digest == sha256(path.read_bytes()),
                "Kurulu ikili önceden doğrulanan SHA-256 ile eşleşmiyor")
        rows.append(f"{path}\t{digest}\t{receipt['git_sha']}")
    require(not manifest.is_symlink() and manifest.read_bytes() == ("\n".join(rows) + "\n").encode(),
            "Kurulum manifesti farklı")


def readonly(path):
    return bool(path.stat().st_file_attributes & stat.FILE_ATTRIBUTE_READONLY)


def install_test(package, receipt, target, env, cwd):
    dest, state = cwd / "bin", cwd / "veri"
    manifest = state / "kurulum-v1.tsv"
    installed = [dest / name for name in receipt["sha256"]]
    final_windows = target == WINDOWS and "arsiv_sha256" in receipt
    if final_windows:
        sources = [package / name for name in receipt["sha256"]]
        require(all(map(readonly, sources)), "Nihai Windows kaynakları salt okunur olmalı")
    if target == WINDOWS:
        cmd = powershell(env) + ["-File"]
        install = cmd + [SCRIPTS / "kur.ps1", "-Artefakt", package, "-Hedef", dest, "-Veri", state]
        remove = cmd + [SCRIPTS / "kaldir.ps1", "-Veri", state]
    else:
        install = ["/bin/bash", SCRIPTS / "kur.sh", "--artefakt", package, "--hedef", dest, "--veri", state]
        remove = ["/bin/bash", SCRIPTS / "kaldir.sh", "--veri", state]
    run(install, env, cwd, stage="Kurulum")
    check_install(manifest, installed, receipt)
    try:
        if final_windows:
            require(not any(map(readonly, installed)), "Kurulu Windows ikilisi salt okunur")
        result = exercise(env, cwd, installed, receipt)
    finally:
        check_install(manifest, installed, receipt)
        run(remove, env, cwd, stage="Kaldırma")
        require(not any(os.path.lexists(p) for p in [manifest, *installed]),
                "Kurulu ikili veya manifest kaldı")
    if final_windows:
        require(all(map(readonly, sources)), "Kaynağın salt okunur özniteliği değişti")
        result.update(kaynak_salt_okunur=True, kurulu_salt_okunur_degil=True)
    return result


def test_device(package, sha, openssl, *, profile=None, kume_path=None, archive=None):
    require((kume_path is None) == (archive is None), "--kume ve --arsiv birlikte verilmeli")
    if kume_path is not None:
        kume, platform_name = KABUL["kume_oku"](kume_path, archive, package, sha, profile)
    with tempfile.TemporaryDirectory(prefix="zee-p29-") as folder:
        root = Path(folder).resolve()
        preflight = clean_env(root / "pre-home", root / "pre-tmp")
        target, version = device(preflight, root, profile=profile)
        receipt = verify(package, sha, target, openssl, preflight, root)
        if kume_path is not None:
            require(receipt["surum"] == kume["etiket"][1:], "P29 paket sürümü etiketten farklı")
            receipt.update(KABUL["paket_bagi"](package, kume, platform_name))
        work = root / "test"
        work.mkdir()
        env = clean_env(work / "home", work / "tmp")
        result = install_test(package, receipt, target, env, work)
    if profile:
        scope = {"sema": f"zee-p29-{profile}-v1", "fiziksel_cihaz_kaniti": False}
        if profile == "windows-10-22h2":
            scope["display_version"] = "22H2"
    else:
        del result["derleme"]
        scope = {"sema": "zee-p29-cihaz-v1", "sanal_belirtisi": False}
    report = {**scope, "durum": "sahip-incelemesi-gerekli",
              "utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
              "platform": target, "os": version,
              "path": WINDOWS_PATH if target == WINDOWS else UNIX_PATH,
              "baslangic_ev_ve_gecici_dizin_bos": True, "rust_ve_brew_path": False,
              "paket": receipt, **result, "kaldirma_sonrasi_ikili_ve_manifest_yok": True,
              "cikis": dict.fromkeys(["imza", "kur", "surum", "program", "dillsp", "kaldir"], 0)}
    if kume_path is not None:
        report["kume"] = kume
        KABUL["ARSIV"]["karsilastir"](archive, package, kume, platform_name)
        KABUL["denetle"](report, kume, platform_name, package)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--artefakt", type=Path, required=True)
    parser.add_argument("--sha", required=True, help="Sürümden bağımsız olarak doğrulanmış kaynak SHA")
    parser.add_argument("--openssl", type=Path, required=True, help="Güvenilir OpenSSL 3+ tam yolu")
    parser.add_argument("--rapor", type=Path, required=True)
    parser.add_argument("--kume", type=Path, help="Nihai kabul için çalışma ve paket kümesi JSON dosyası")
    parser.add_argument("--arsiv", type=Path, help="Nihai kabul için sınanacak özgün .tar.gz paketi")
    group = parser.add_mutually_exclusive_group()
    for name, help_text in [("windows-10-22h2", "Windows 10 22H2 x64 masaüstü"),
                            ("ubuntu-24-04", "Ubuntu 24.04 x86_64"),
                            ("macos-15", "macOS 15 arm64")]:
        group.add_argument("--" + name, dest="profile", action="store_const", const=name,
                           help=help_text + " için fiziksel veya sanal makinede sına")
    args = parser.parse_args()
    require(not os.path.lexists(args.rapor), "Rapor hedefi zaten var")
    require(not args.artefakt.is_symlink(), "Paket dizini sembolik bağ olamaz")
    result = test_device(args.artefakt.resolve(strict=True), args.sha, args.openssl,
                         profile=args.profile, kume_path=args.kume, archive=args.arsiv)
    with args.rapor.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(result, out, indent=2, ensure_ascii=False)
        out.write("\n")
    if args.profile:
        print("P29 sistem denemesi geçti. Sürüm ve temiz ortam için sahip incelemesi gerekir.")
    else:
        print("P29 denemesi geçti. Fiziksel cihaz ve temiz ortam için sahip incelemesi gerekir.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, IndexError, AttributeError, OSError,
            subprocess.SubprocessError) as error:
        sys.exit("P29 reddedildi. " + (str(error) if type(error) is ValueError else type(error).__name__))
