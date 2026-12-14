#!/usr/bin/env python3
"""K-478. Donanım, imza, kurulum ve LSP kabul sınırları."""
import json
import os
from pathlib import Path
import runpy
import shutil
import tempfile
import unittest
from unittest.mock import patch

P29 = runpy.run_path(str(Path(__file__).resolve().parents[1] / "p29-cihaz.py"))
SHA = "3fe51d56b6f2f1deda571fe2d45a457c6a1ca090"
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
        uri = "file:///tani.dil"
        build = {"source_sha": SHA}
        init = {"id": 1, "result": {"capabilities": {"textDocumentSync": 2},
                                     "serverInfo": {"zeeBuild": build}}}
        diag = {"method": "textDocument/publishDiagnostics",
                "params": {"uri": uri, "diagnostics": [{"code": "A001"}]}}
        end = {"id": 2, "result": None}
        valid = [init, diag, end]
        P29["check_lsp"](valid, uri, build)
        for args in [(valid, uri + "x", build), (valid, uri, {}), ([init, end], uri, build),
                     ([init, end, diag], uri, build), ([init, diag, diag, end], uri, build),
                     ([diag, init, diag, end], uri, build), ([init, diag, end, diag], uri, build),
                     ([init, diag, {**end, "result": False}], uri, build)]:
            with self.assertRaises(ValueError):
                P29["check_lsp"](*args)
        diag["params"]["diagnostics"][0]["code"] = "A002"
        with self.assertRaises(ValueError):
            P29["check_lsp"](valid, uri, build)


if __name__ == "__main__":
    unittest.main()
