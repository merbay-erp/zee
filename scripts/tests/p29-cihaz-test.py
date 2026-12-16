#!/usr/bin/env python3
"""K-478. Donanım, imza, kurulum ve LSP kabul sınırları."""
from copy import deepcopy
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import Mock, patch

P29 = runpy.run_path(str(Path(__file__).resolve().parents[1] / "p29-cihaz.py"))
SHA = "3fe51d56b6f2f1deda571fe2d45a457c6a1ca090"
WIN10 = dict(version="10.0.19045", productType=1, architecture=9, ubr=1234, displayVersion="22H2")
BUILD = dict(source_sha=SHA, version="1.0.0-dev", schema="zee-build-v1",
             dirty=False, channel="development", source_date="2026-12-14")
# v1.0.0-rc.5 Windows x86_64 imzalı özetleri. Test ikili çalıştırmaz.
SUMS = (b"5739740257109e03c9a7ff6f33da77467c22f5f0e89975689355b11c734a1f39  dil.exe\n"
        b"6f905436e29dea85055931116dc3852b0b8516f0091642f97e870787bc0d497d  dillsp.exe\n")
SIG = {
    "acik_anahtar": "ee5320f7174aab8cb85af77fc1d797e2c20203a9a47718ae5a24a4f202d5ffc5",
    "anahtar_kimligi": "sha256:50149cf7aa2d3cfff2e326413d704349ad1cd11c84cf4e31a1e428cec7268456",
    "dosya": "SHA256SUMS",
    "ed25519": ("e441c287a0ef12c2da80371614dcb7245cffa6ba67d2bc072ac09eea540017e6"
                "aea602b3d0f8c4861b31a3812ed266c219677d24ebe217f90518925048ad5606"),
    "sema": "zee-surum-imza-v1",
    "sha256": "551c47b917fdc88c25e9b2579668e87b601a6ba25ce141821b0c98df048c2e3e",
}


class Tests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="p29-test-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.package = self.root / "pkg"
        self.package.mkdir()
        self.env = P29["clean_env"](self.root / "home", self.root / "tmp")

    def test_receipt_version_excludes_model(self):
        facts = dict(hypervisor=False, desktop=True, architecture=9, version="10.0.26100.1234",
                     manufacturer="OEM", model="Example")
        self.assertEqual(P29["windows_version"](facts), "10.0.26100.1234")
        for bad in [dict(hypervisor=True), dict(hypervisor=None), dict(desktop=False),
                    dict(architecture=12), dict(manufacturer="VMware"), dict(model="Virtual Machine"),
                    dict(model=""), dict(version="10.0.26100"), dict(manufacturer="QEMU")]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                P29["windows_version"]({**facts, **bad})

    def test_ci_rejected_and_home_empty(self):
        with patch.dict(os.environ, {"CI": "true"}), self.assertRaisesRegex(ValueError, "CI"):
            P29["device"](self.env, self.root)
        self.assertFalse(any(Path(self.env["HOME"]).iterdir()))
        self.assertFalse(any(Path(self.env["TMPDIR"]).iterdir()))
        self.assertNotIn("RUSTUP_HOME", self.env)

    def test_windows_10_requires_desktop_x64_version_and_numeric_ubr(self):
        check = P29["windows_10_version"]
        self.assertEqual(check(WIN10), "10.0.19045.1234")
        for field, values in {
            "version": ["10.0.19044", "10.0.22621", "10.0.19045.1", None, 19045],
            "displayVersion": ["21H2", "22H2 ", 22, None],
            "architecture": [0, 12, "9", 9.0, True, [9, 12]],
            "productType": [2, 3, True, 1.0, "1", None],
            "ubr": [True, None, "1234", 1.0, -1, 2**32],
        }.items():
            for value in values:
                with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                    check({**WIN10, field: value})
            with self.assertRaises(ValueError):
                check({k: v for k, v in WIN10.items() if k != field})
        for data in [None, [], {**WIN10, "extra": "unexpected"}]:
            with self.assertRaises(ValueError):
                check(data)

    def test_unix_profiles_require_exact_release_and_architecture(self):
        device = P29["device"]
        with patch.dict(os.environ, {}, clear=True), patch.object(sys, "platform", "darwin"), \
                patch("platform.machine", return_value="arm64"), \
                patch.dict(device.__globals__, run=Mock(return_value=b"15.7.4\n")):
            self.assertEqual(device(self.env, self.root, profile="macos-15"), (P29["MAC"], "15.7.4"))
            with patch.dict(device.__globals__, run=Mock(return_value=b"16.0")), self.assertRaises(ValueError):
                device(self.env, self.root, profile="macos-15")
            with self.assertRaises(ValueError):
                device(self.env, self.root, profile="ubuntu-24-04")
        release = {"ID": "ubuntu", "VERSION_ID": "24.04"}
        with patch.dict(os.environ, {}, clear=True), patch.object(sys, "platform", "linux"), \
                patch("platform.machine", return_value="x86_64"), \
                patch("platform.release", return_value="6.8.0-155-private"), \
                patch("os.confstr", return_value="glibc 2.39", create=True), \
                patch("platform.freedesktop_os_release", return_value=release, create=True):
            self.assertEqual(device(self.env, self.root, profile="ubuntu-24-04"),
                             (P29["LINUX"], "Ubuntu 24.04 / Linux 6.8.0-155 / glibc 2.39"))
            with patch("platform.machine", return_value="aarch64"), self.assertRaises(ValueError):
                device(self.env, self.root, profile="ubuntu-24-04")
            release["VERSION_ID"] = "26.04"
            with self.assertRaises(ValueError):
                device(self.env, self.root, profile="ubuntu-24-04")

    def test_windows_10_query_only_requests_os_version_and_architecture(self):
        cmd = Mock(return_value=json.dumps(WIN10).encode())
        device = P29["device"]
        with patch.dict(os.environ, {}, clear=True), patch.object(sys, "platform", "win32"), \
                patch.dict(device.__globals__, {"run": cmd}):
            env = {"SystemRoot": str(self.root)}
            self.assertEqual(device(env, self.root, profile="windows-10-22h2"),
                             (P29["WINDOWS"], "10.0.19045.1234"))
            query = cmd.call_args.args[0][-1]
            for field in ("Win32_OperatingSystem", "ProductType", "Win32_Processor", "Architecture",
                          "Version", "UBR", "DisplayVersion"):
                self.assertIn(field, query)
            for field in ("ComputerSystem", "Manufacturer", "Model", "Hypervisor", "ComputerName"):
                self.assertNotIn(field.lower(), query.lower())
            cmd.return_value = b'{"productType": 3, ' + json.dumps(WIN10).encode()[1:]
            with self.assertRaisesRegex(ValueError, "Yinelenen"):
                device(env, self.root, profile="windows-10-22h2")

    def test_windows_failures_distinguish_query_install_and_remove_without_output(self):
        env = dict(self.env, SystemRoot=str(self.root))
        failed = subprocess.CompletedProcess([], 1, stdout=b"private-output", stderr=b"private-error")
        with patch.dict(os.environ, {}, clear=True), patch.object(sys, "platform", "win32"), \
                patch("subprocess.run", return_value=failed):
            with self.assertRaisesRegex(ValueError, r"^Windows sürüm sorgusu \(powershell.exe\) çıkışı 1$"):
                P29["device"](env, self.root, profile="windows-10-22h2")
        install = P29["install_test"]
        args = self.package, {"sha256": {}}, P29["WINDOWS"], env, self.root
        ok = subprocess.CompletedProcess([], 0, stdout=b"")
        for stage, steps in [("Kurulum", [failed]), ("Kaldırma", [ok, failed])]:
            mock = Mock()
            with patch("subprocess.run", side_effect=steps) as run, \
                    patch.dict(install.__globals__, check_install=Mock(), exercise=mock), \
                    self.assertRaisesRegex(ValueError, rf"^{stage} \(powershell.exe\) çıkışı 1$"):
                install(*args)
            self.assertEqual(run.call_count, len(steps))
            self.assertEqual(mock.call_count, len(steps) - 1)
        for error, reason in [(subprocess.TimeoutExpired("private-command", 90), "zaman aşımı"),
                              (OSError("private-path"), "başlatılamadı")]:
            with patch("subprocess.run", side_effect=error), \
                    self.assertRaisesRegex(ValueError, rf"^Kurulum \(powershell.exe\) {reason}$"):
                install(*args)

    def test_windows_10_rejects_ci_container_other_platform_and_32bit_python(self):
        device = P29["device"]
        cmd = Mock()
        for platform, bits, env in [("darwin", 64, {}), ("win32", 32, {})] + [
                ("win32", 64, {k: "1"}) for k in ("CI", "GITHUB_ACTIONS", "TF_BUILD",
                                                  "CONTAINER_SANDBOX_MOUNT_POINT", "DOTNET_RUNNING_IN_CONTAINER")]:
            with self.subTest(platform=platform, bits=bits, env=env), patch.dict(os.environ, env, clear=True), \
                    patch.object(sys, "platform", platform), patch.object(sys, "maxsize", 2**(bits-1)-1), \
                    patch.dict(device.__globals__, {"run": cmd}), self.assertRaises(ValueError):
                device(self.env, self.root, profile="windows-10-22h2")
        cmd.assert_not_called()

    def test_windows_10_cli_report_is_separate_from_physical_acceptance(self):
        for flag in [[], ["--windows-10-22h2"]]:
            report = self.root / ("windows-10.json" if flag else "physical.json")
            args = ["p29-cihaz.py", *flag, "--artefakt", str(self.package), "--sha", SHA,
                    "--openssl", str(self.root / "ssl"), "--rapor", str(report)]
            device = Mock(return_value=(P29["WINDOWS"], "10.0.19045.1234"))
            verify = Mock(return_value={"git_sha": SHA})
            install = Mock(return_value={"program": "Dünyaya merhaba\n", "derleme": BUILD,
                                         "didOpen": "A001", "lsp_cli_ayni_derleme": True})
            with patch.object(sys, "argv", args), patch("builtins.print"), \
                    patch.dict(P29["main"].__globals__, device=device, verify=verify, install_test=install):
                P29["main"]()
            self.assertEqual(device.call_args.kwargs, {"profile": "windows-10-22h2" if flag else None})
            verify.assert_called_once()
            install.assert_called_once()
            self.assertEqual(install.call_args.args[1], verify.return_value)
            data = json.loads(report.read_bytes())
            self.assertEqual(data["durum"], "sahip-incelemesi-gerekli")
            self.assertEqual(data["os"], "10.0.19045.1234")
            self.assertEqual(data["didOpen"], "A001")
            self.assertIs(data["kaldirma_sonrasi_ikili_ve_manifest_yok"], True)
            if flag:
                self.assertEqual(data["sema"], "zee-p29-windows-10-22h2-v1")
                self.assertEqual(data["display_version"], "22H2")
                self.assertIs(data["fiziksel_cihaz_kaniti"], False)
                self.assertNotIn("sanal_belirtisi", data)
                self.assertEqual(data["derleme"], BUILD)
            else:
                self.assertEqual(data["sema"], "zee-p29-cihaz-v1")
                self.assertIs(data["sanal_belirtisi"], False)
                self.assertNotIn("derleme", data)
                self.assertNotIn("display_version", data)

    def test_official_windows_signature_and_alterations(self):
        openssl = Path(os.getenv("ZEE_OPENSSL") or shutil.which("openssl") or "")
        self.assertTrue(openssl.is_file(), "Test için ZEE_OPENSSL ile OpenSSL 3+ seçin")

        def verify(sig, sums=SUMS):
            (self.package / "SHA256SUMS.zee-imza").write_text(json.dumps(sig), encoding="utf-8")
            return P29["verify_signature"](self.package, sums, openssl, self.env, self.root)

        self.assertEqual(verify(SIG), SIG["anahtar_kimligi"])
        for bad in [dict(acik_anahtar="0" * 64), dict(anahtar_kimligi="sha256:" + "0" * 64),
                    dict(ed25519="a" * 128), dict(dosya="farkli"), dict(sema="gecersiz")]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                verify({**SIG, **bad})
        with self.assertRaises(ValueError):
            verify({**SIG, "sha256": P29["sha256"](SUMS + b"\n")}, SUMS + b"\n")

    def test_quarantine_stops_before_install(self):
        for name in ["dil", "dillsp", "GIT_SHA", "SHA256SUMS", "SHA256SUMS.zee-imza", "provenance.intoto.json"]:
            (self.package / name).touch()
        with patch.dict(P29["verify"].__globals__, {"run": lambda *args: b"com.apple.quarantine\n"}):
            with self.assertRaisesRegex(ValueError, "Karantinalı"):
                P29["verify"](self.package, SHA, P29["MAC"], self.root / "ssl", self.env, self.root)


    def test_provenance_requires_source_platform_hashes_and_static_crt(self):
        pkg = self.package
        (pkg / "GIT_SHA").write_text(SHA, encoding="ascii")
        (pkg / "SHA256SUMS.zee-imza").touch()
        hashes = {}
        for name in ("dil.exe", "dillsp.exe"):
            (pkg / name).write_bytes(name.encode())
            hashes[name] = P29["sha256"](name.encode())
        sums = "".join(f"{h}  {n}\n" for n, h in hashes.items()).encode("ascii")
        (pkg / "SHA256SUMS").write_bytes(sums)
        args = dict(gitCommit=SHA, platform=P29["WINDOWS"], crtLinkage="static",
                    buildEnvironment={"gitCommit": SHA}, surum="1.0.0-dev")
        doc = {"_type": "https://in-toto.io/Statement/v1",
               "predicateType": "https://slsa.dev/provenance/v1",
               "subject": [{"name": n, "digest": {"sha256": h}} for n, h in hashes.items()],
               "predicate": {"buildDefinition": {"externalParameters": args},
                             "zeeTekrarUretim": {"ikiTemizKlonEsit": True}}}

        def check():
            (pkg / "provenance.intoto.json").write_bytes(json.dumps(doc).encode())
            return P29["verify"](pkg, SHA, P29["WINDOWS"], self.root / "ssl", self.env, self.root)

        with patch.dict(P29["verify"].__globals__, {"verify_signature": lambda *a: "fixture"}):
            self.assertEqual(check()["sha256"], hashes)
            for key, value in [("gitCommit", "1"*40), ("platform", P29["MAC"]),
                               ("crtLinkage", "dynamic"), ("buildEnvironment", {"gitCommit": "2"*40})]:
                with patch.dict(args, {key: value}), self.assertRaisesRegex(ValueError, "Provenance"):
                    check()
            doc["subject"][0]["digest"]["sha256"] = "0"*64
            with self.assertRaisesRegex(ValueError, "Provenance"):
                check()
            (pkg / "dil.exe").write_bytes(b"x")
            with self.assertRaisesRegex(ValueError, "SHA256SUMS"):
                check()

    def test_manifest_and_hash(self):
        names = [self.root / n for n in ("dil.exe", "dillsp.exe")]
        manifest = self.root / "kurulum-v1.tsv"
        rows = ["# zee-kurulum-1", "# dosya\tsha256\tkaynak_git_sha"]
        hashes = {}
        for path in names:
            path.write_bytes(path.name.encode())
            hashes[path.name] = P29["sha256"](path.read_bytes())
            rows.append(f"{path}\t{hashes[path.name]}\t{SHA}")
        manifest.write_bytes(("\n".join(rows) + "\n").encode())
        args = (manifest, names, {"git_sha": SHA, "sha256": hashes})
        P29["check_install"](*args)
        manifest.write_bytes(manifest.read_bytes() + b"\n")
        with self.assertRaisesRegex(ValueError, "manifest"):
            P29["check_install"](*args)
        names[0].write_bytes(b"degisti")
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            P29["check_install"](*args)

    def test_lsp_requires_didopen_for_correct_uri_build_and_order(self):
        uri = (self.root / "tani.dil").as_uri()
        build = BUILD
        info = {"name": "dillsp", "version": build["version"], "zeeBuild": build}
        init = {"id": 1, "result": {"capabilities": {"textDocumentSync": 2}, "serverInfo": info}}
        diag = {"method": "textDocument/publishDiagnostics",
                "params": {"uri": uri, "diagnostics": [{"code": "A001"}]}}
        end = {"id": 2, "result": None}
        valid = [init, diag, end]

        def exercise(replies, expected=SHA):
            frames = b"".join(P29["LSP"]["lsp_cerceve"]({"jsonrpc": "2.0", **r}) for r in replies)
            outputs = iter([json.dumps(build).encode(), "Dünyaya merhaba\n".encode(), frames])
            receipt = {"git_sha": expected, "surum": build["version"]}
            with patch.dict(P29["exercise"].__globals__, {"run": lambda *args: next(outputs)}):
                return P29["exercise"](self.env, self.root, ["dil", "dillsp"], receipt)

        self.assertEqual(exercise(valid), {"program": "Dünyaya merhaba\n", "derleme": build, "didOpen": "A001",
                                           "lsp_cli_ayni_derleme": True})
        with self.assertRaises(ValueError):
            exercise(valid, "2" * 40)
        for altered in ([init, end], [init, end, diag], [init, diag, diag, end],
                        [diag, init, diag, end], [init, diag, end, diag],
                        [init, diag, {**end, "result": False}]):
            with self.assertRaises(ValueError):
                exercise(altered)
        for obj, bad in [(info, {"zeeBuild": {}}), (diag["params"], {"uri": uri + "x"}),
                         (diag["params"], {"diagnostics": [{"code": "A002"}]})]:
            with patch.dict(obj, bad), self.assertRaises(ValueError):
                exercise(valid)


class FinalReportTests(unittest.TestCase):
    """K-507. Yalnız geçici yapısal test verisi. İmza testi yukarıda ayrı yürür."""
    def setUp(self):
        fixture = runpy.run_path(str(Path(__file__).with_name("yayin-kumesi-test.py")))
        self.fixture = fixture["Yayin"]()
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.sha = fixture["SHA"]
        self.api = P29["KABUL"]
        self.check = self.api["denetle"]
        self.root = self.fixture.kok.parent

    def prepare(self, platform):
        profile, target, _ = self.api["HEDEFLER"][platform]
        package = self.fixture.kok / f"surum-{self.sha}-{platform}"
        self.fixture.yaz(package, target, "1.0.0")
        provenance = package / "provenance.intoto.json"
        doc = json.loads(provenance.read_bytes())
        doc["predicate"]["buildDefinition"]["externalParameters"]["sourceDateEpoch"] = 1735689600
        provenance.write_bytes(json.dumps(doc).encode())
        sha256 = P29["sha256"]
        signature = {**SIG, "ed25519": "0" * 128, "sha256": sha256((package / "SHA256SUMS").read_bytes())}
        (package / "SHA256SUMS.zee-imza").write_bytes(json.dumps(signature).encode())
        archive = self.root / f"zee-v1.0.0-{platform}.tar.gz"
        with tarfile.open(archive, "w:gz", format=tarfile.GNU_FORMAT) as tar:
            for path in package.iterdir():
                info = tar.gettarinfo(str(path), arcname="./" + path.name)
                info.mode = 0o755 if path.name in ("dil", "dillsp") else 0o644
                with path.open("rb") as stream:
                    tar.addfile(info, stream)
        kume = {"sema": "zee-yayin-kumesi-1", "etiket": "v1.0.0", "sha": self.sha,
                "tree": "2" * 40, "run_id": "55", "run_attempt": "1", "rc_sha256": "3" * 64,
                "paketler": {ad: sha256(ad.encode()) for ad in self.api["HEDEFLER"]}}
        kume["paketler"][platform] = sha256(archive.read_bytes())
        kume_path = self.root / "kume.json"
        kume_path.write_bytes(json.dumps(kume).encode())
        return package, archive, kume, kume_path, profile, target

    def exercise(self, platform):
        package, archive, kume, kume_path, profile, target = self.prepare(platform)
        os_version = {"linux-x86_64": "Ubuntu 24.04 / Linux 6.8.0-155 / glibc 2.39",
                      "windows-x86_64": "10.0.19045.2006", "macos-arm64": "15.8.3"}[platform]
        output = {"program": "Dünyaya merhaba\n", "lsp_cli_ayni_derleme": True, "didOpen": "A001",
                  "derleme": {**BUILD, "source_sha": self.sha, "source_date": "2025-01-01",
                              "version": "1.0.0", "channel": "stable"}}
        if platform == "windows-x86_64":
            output.update(kaynak_salt_okunur=True, kurulu_salt_okunur_degil=True)
        path = self.root / f"test-raporu-{platform}.json"
        argv = ["p29-cihaz.py", "--" + profile, "--artefakt", str(package), "--sha", self.sha,
                "--openssl", str(self.root / "ssl"), "--rapor", str(path),
                "--kume", str(kume_path), "--arsiv", str(archive)]
        with patch.object(sys, "argv", argv), patch("builtins.print"), \
                patch.dict(P29["main"].__globals__, device=Mock(return_value=(target, os_version)),
                        verify_signature=Mock(return_value=SIG["anahtar_kimligi"]),
                        install_test=Mock(return_value=output), run=Mock(return_value=b"")):
            P29["main"]()
        report = json.loads(path.read_bytes())
        self.assertEqual(report["durum"], "sahip-incelemesi-gerekli")
        self.assertEqual(report["kume"], kume)
        self.assertEqual(report["paket"]["arsiv_sha256"], kume["paketler"][platform])
        return report, kume, platform, package

    def test_each_platform_needs_its_own_os_and_profile(self):
        for platform in self.api["HEDEFLER"]:
            report, *args = self.exercise(platform)
            self.check(report, *args)
            for key in report:
                with self.subTest(platform=platform, missing=key), self.assertRaises(ValueError):
                    self.check({k: v for k, v in report.items() if k != key}, *args)
            for version in ("10.0.20348.1", "10.0.19045.4294967296", "16.1",
                            "Ubuntu 24.04 / Linux 6.8.1 / glibc 2.40"):
                with self.subTest(platform=platform, os=version), self.assertRaises(ValueError):
                    self.check({**report, "os": version}, *args)

    def test_wrong_binding_result_or_type_blocks_release(self):
        report, *args = self.exercise("windows-x86_64")
        for key, value in [
            ("durum", "onaylandi"), ("platform", P29["MAC"]), ("fazla", True),
            ("sema", "zee-p29-cihaz-v1"), ("display_version", "21H2"), ("utc", "2000-01-01T00:00:00+00:00"),
            ("fiziksel_cihaz_kaniti", 0), ("path", "/usr/bin"), ("kaynak_salt_okunur", False),
            ("kurulu_salt_okunur_degil", 1), ("baslangic_ev_ve_gecici_dizin_bos", False),
            ("rust_ve_brew_path", 0), ("kaldirma_sonrasi_ikili_ve_manifest_yok", False),
            ("program", "x"), ("didOpen", "A002"), ("lsp_cli_ayni_derleme", 1),
            ("cikis/imza", False), ("cikis/dillsp", 0.0), ("cikis/kaldir", 1),
            ("derleme/source_sha", "b" * 40), ("derleme/version", "1.0.0-dev"),
            ("derleme/channel", "beta"), ("derleme/dirty", 0), ("derleme/source_date", "2025-01-02"),
            ("kume/sha", "a" * 40), ("kume/tree", "f" * 40), ("kume/etiket", "v1.0.1"),
            ("kume/run_id", "56"), ("kume/run_attempt", "2"), ("kume/rc_sha256", "4" * 64),
            ("kume/paketler/macos-arm64", "b" * 64), ("paket/arsiv_sha256", "c" * 64),
            ("paket/yayinci", "x"), ("paket/surum", "1.0.1"), ("paket/git_sha", SHA),
            ("paket/sha256/dil.exe", "a" * 64), ("paket/imza_sha256", "a" * 64),
            ("paket/sha256sums", "a" * 64), ("paket/provenance_sha256", "a" * 64),
            ("paket/sbom_sha256", "a" * 64),
        ]:
            copy = item = deepcopy(report)
            *parents, field = key.split("/")
            for name in parents:
                item = item[name]
            item[field] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.check(copy, *args)
        for key in report["cikis"]:
            copy = deepcopy(report)
            del copy["cikis"][key]
            with self.assertRaises(ValueError):
                self.check(copy, *args)

    def test_accepted_package_files_cannot_change(self):
        report, kume, platform, package = self.exercise("linux-x86_64")
        for path in package.iterdir():
            data = path.read_bytes()
            path.write_bytes(data + b" ")
            with self.subTest(path=path.name), self.assertRaises(ValueError):
                self.check(report, kume, platform, package)
            path.write_bytes(data)

    def test_invalid_inputs_stop_before_device_test(self):
        package, archive, kume, path, profile, _ = self.prepare("linux-x86_64")
        device = Mock()
        with patch.dict(P29["test_device"].__globals__, device=device):
            for changes in ({"profile": None}, {"profile": "macos-15"}, {"sha": "4" * 40},
                            {"archive": None}, {"kume_path": None}):
                args = dict(profile=profile, sha=self.sha, kume_path=path, archive=archive)
                with self.assertRaises(ValueError):
                    P29["test_device"](package, openssl=self.root / "ssl", **{**args, **changes})
            for changed in ({"tree": "123"}, {"run_id": True}, {"run_attempt": "0"},
                            {"rc_sha256": None}, {"etiket": "v1.0.0-rc.5"}, {"paketler": {}}):
                path.write_bytes(json.dumps({**kume, **changed}).encode())
                with self.assertRaises(ValueError):
                    self.api["kume_oku"](path, archive, package, self.sha, profile)
            path.write_bytes(b'{"sha":"x",' + json.dumps(kume).encode()[1:])
            with self.assertRaisesRegex(ValueError, "Yinelenen"):
                self.api["kume_oku"](path, archive, package, self.sha, profile)
        device.assert_not_called()

    def test_readonly_source_and_writable_copies_mandatory_on_windows(self):
        receipt = {"arsiv_sha256": "0" * 64, "sha256": {"dil.exe": "", "dillsp.exe": ""}}
        install = P29["install_test"]
        env = {"SystemRoot": str(self.root)}
        for flags in ([False], [True, True, True], [True, True, False, False, False],
                      [True, True, False, False, True, True]):
            with patch.dict(install.__globals__, run=Mock(), exercise=Mock(return_value={}),
                            check_install=Mock(), readonly=Mock(side_effect=flags)):
                args = self.root, receipt, P29["WINDOWS"], env, self.root
                if len(flags) == 6:
                    self.assertEqual(install(*args), {"kaynak_salt_okunur": True, "kurulu_salt_okunur_degil": True})
                else:
                    with self.assertRaisesRegex(ValueError, "salt okunur"):
                        install(*args)


if __name__ == "__main__":
    unittest.main()
