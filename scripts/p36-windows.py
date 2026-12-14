#!/usr/bin/env python3
"""K-487. P36 Windows seçicilerini faz toplamından ayrı, tam adlarıyla doğrula."""
import csv
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = "5f60c9b6890777cabc6ca00ebaf9cc977c49a1ce"
TARGETS = {"dil": ["--lib"], "semantic_regresyon_korpusu_testi": ["--test", "semantic_regresyon_korpusu_testi"]}


def selectors(path):
    groups = {target: [] for target in TARGETS}
    with path.open(encoding="utf-8", newline="") as stream:
        for row in csv.reader(stream, delimiter="\t"):
            if row[:2] != [BASE, "Windows"]:
                continue
            _, _, target, name, status, _, _ = row
            if target not in groups or not re.fullmatch(r"\w+(?:::\w+)*", name) or status != "gecti":
                raise ValueError("Geçersiz Windows seçicisi")
            groups[target].append(name)
    if any(len(names) != 3 or len(set(names)) != 3 for names in groups.values()):
        raise ValueError("Her hedefte üç farklı Windows seçicisi olmalı")
    return groups


def verify(output, names):
    lines = [line for line in output.splitlines() if line.startswith("test ") and not line.startswith("test result:")]
    expected = sorted(f"test {name} ... ok" for name in names)
    if sorted(lines) != expected:
        raise ValueError("Windows vaka adları veya sonuçları beklenenlerle eşleşmedi")


def head():
    return subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()


def main():
    if sys.platform != "win32":
        raise SystemExit("P36 Windows vakaları Windows üzerinde çalıştırılmalıdır")
    dest = ROOT / "compiler/target/p36-windows.json"
    dest.unlink(missing_ok=True)
    source = head()
    groups = selectors(ROOT / "docs/p36-ignored-20261214.tsv")
    for target, names in groups.items():
        command = ["cargo", "test", "--locked", "--profile", "dev", "--target-dir",
                   "target/faz-kosusu", *TARGETS[target], "--", "--exact", "--test-threads=1", *names]
        result = subprocess.run(command, cwd=ROOT / "compiler", stdout=subprocess.PIPE,
                                encoding="utf-8", errors="replace", check=False)
        print(result.stdout, flush=True)
        result.check_returncode()
        verify(result.stdout, names)
    if source != head():
        raise SystemExit("P36 çalışırken HEAD değişti")
    report = {"schema": "zee-p36-windows-1", "source_sha": source, "passed": groups}
    dest.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
