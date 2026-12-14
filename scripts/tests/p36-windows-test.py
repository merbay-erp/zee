#!/usr/bin/env python3
"""Windows işinin atlanan, eksik, yinelenen veya başka adlı bir vakayı saymasını önle."""
import runpy
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
P36 = runpy.run_path(str(ROOT / "scripts/p36-windows.py"))
TABLE = ROOT / "docs/p36-ignored-20261214.tsv"


class WindowsReport(unittest.TestCase):
    def test_exact(self):
        for names in P36["selectors"](TABLE).values():
            lines = [f"test {name} ... ok" for name in names]
            P36["verify"]("running 3 tests\r\n" + "\r\n".join(reversed(lines))
                          + "\r\ntest result: ok. 3 passed; 0 failed; 0 ignored", names)
            for bad in ([], lines[:2], lines + lines[:1], [*lines[:2], "test yabanci ... ok"],
                        [*lines[:2], lines[2].replace(" ... ok", " ... ignored")]):
                with self.subTest(bad=bad), self.assertRaises(ValueError):
                    P36["verify"]("\n".join(bad), names)

    def test_table(self):
        rows = [r for r in TABLE.read_text(encoding="utf-8").splitlines()
                if r.startswith(P36["BASE"] + "\tWindows\t")]
        self.assertEqual(len(rows), 6)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "cases.tsv"
            for bad in (rows[1:], [rows[1], *rows[1:]], [rows[0].replace("::", "-"), *rows[1:]]):
                path.write_text("\n".join(bad), encoding="utf-8")
                with self.assertRaises(ValueError):
                    P36["selectors"](path)


if __name__ == "__main__":
    unittest.main()
