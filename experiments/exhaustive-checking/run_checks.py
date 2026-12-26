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
PROGRAMS = {
    "integer-square-root-d24": ("krok: u32 = 2048", "krok: u32 = 1024"),
    "multiplication-d12": ("while y > 0", "while y > 1"),
    "addition-d12": ("return suma + p * misce;", "return suma;"),
}


def run_program(path):
    r = subprocess.run([sys.executable, ANU, path], capture_output=True, text=True, encoding="utf-8")
    return r.returncode, r.stdout.strip(), r.stdout + r.stderr


failures = 0
for name, (expected_fragment, mutated_fragment) in PROGRAMS.items():
    path = os.path.join(HERE, name + ".anu")
    with open(path, encoding="utf-8") as f:
        source_text = f.read()
    expected_output = source_text.split("// output:")[1].strip()
    exit_code, stdout, output = run_program(path)
    if exit_code != 0 or stdout != expected_output:
        failures += 1
        print(f"FAIL {name}: expected output {expected_output!r}, got exit code {exit_code}\n{output}")
    assert source_text.count(expected_fragment) == 1, name
    with tempfile.TemporaryDirectory() as tmp:
        mutated_source = os.path.join(tmp, "mutated_source.anu")
        with open(mutated_source, "w", encoding="utf-8", newline="\n") as f:
            f.write(source_text.replace(expected_fragment, mutated_fragment))
        exit_code, _, output = run_program(mutated_source)
    if exit_code == 0 or "assertion failed" not in output:
        failures += 1
        print(f"FAIL {name}: mutated program did not stop at the asserted condition\n{output}")
    print(f"PASS {name}: verified expected output {expected_output!r}")
sys.exit(1 if failures else 0)
