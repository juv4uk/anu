#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Exhaustive checks: correct programs finish, and mutated programs must stop."""
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ANU = os.path.join(HERE, "..", "..", "anu.py")
# Program: (text to replace, replacement text).
PROHRAMY = {
    "integer-square-root-d24": ("krok: u32 = 2048", "krok: u32 = 1024"),
    "multiplication-d12": ("while y > 0", "while y > 1"),
    "addition-d12": ("return suma + p * misce;", "return suma;"),
}


def zapusk(path):
    r = subprocess.run([sys.executable, ANU, path], capture_output=True, text=True, encoding="utf-8")
    return r.returncode, r.stdout.strip(), r.stdout + r.stderr


vady = 0
for nazva, (dobre, zle) in PROHRAMY.items():
    path = os.path.join(HERE, nazva + ".anu")
    with open(path, encoding="utf-8") as f:
        tekst = f.read()
    chekaly = tekst.split("// output:")[1].strip()
    kod, vyvid, use = zapusk(path)
    if kod != 0 or vyvid != chekaly:
        vady += 1
        print(f"FAIL {nazva}: expected output {chekaly!r}, got exit code {kod}\n{use}")
    assert tekst.count(dobre) == 1, nazva
    with tempfile.TemporaryDirectory() as tmp:
        zipsovana = os.path.join(tmp, "zipsovana.anu")
        with open(zipsovana, "w", encoding="utf-8", newline="\n") as f:
            f.write(tekst.replace(dobre, zle))
        kod, _, use = zapusk(zipsovana)
    if kod == 0 or "assertion failed" not in use:
        vady += 1
        print(f"FAIL {nazva}: mutated program did not stop at the asserted condition\n{use}")
    print(f"PASS {nazva}: verified expected output {chekaly!r}")
sys.exit(1 if vady else 0)
