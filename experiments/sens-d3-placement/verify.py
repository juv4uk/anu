#!/usr/bin/env python3
"""Compare placement.anu with the original SENS implementation at sens/experiments/function-placement/place.py.

    verify.py [PATH_TO_SENS]     default: next to the Anu repository

The program input is read from the ratified SENS record with the same reader as
the original implementation. Expected results are computed by the original.
"""
import itertools
import os
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(HERE)), "tools"))
import core  # noqa: E402
from core_check import Parser, assemble  # noqa: E402

SENS = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "..", "..", "..", "sens")
sys.path.insert(0, os.path.join(SENS, "experiments", "function-placement"))
sys.dont_write_bytecode = True
import place  # noqa: E402

table, fibres, duals = place.read_d3()
names = sorted(table)
number = names.index
spine = ["EMPTY", "ATOM", "CAR", "COND"]  # L5, matching place.solve_d3.
given = ([int(table[n], 2) for n in names] + [number(n) for pair in fibres.values() for n in pair]
         + [number(n) for pair in duals for n in pair] + [number(n) for n in spine] + [number("EMPTY")])

# Compute expected results with the same checks as the original.
laws = [
    lambda p: p["EMPTY"] == "000",
    lambda p: all(p[a][:2] == p[b][:2] for a, b in fibres.values()),
    lambda p: all(int(p[a], 2) ^ int(p[b], 2) == 7 for a, b in duals),
    lambda p: all(p[n].endswith("0") for n in spine) and [p[n] for n in spine] == sorted(p[n] for n in spine),
]
codes = [format(i, "03b") for i in range(8)]
everything = [dict(zip(names, order)) for order in itertools.permutations(codes)]
started = time.time()
expected = []
for chosen in ([0], [0, 1], [0, 1, 2], [0, 1, 2, 3], [1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]):
    found = [p for p in everything if all(laws[i](p) for i in chosen)]
    forced = sum(len({p[n] for p in found}) == 1 for n in names)
    expected.append(f"{len(found)} {forced} {'true' if table in found else 'false'}")
expected += [f"{number(n)} {code}" for n in names for code in sorted({int(p[n], 2) for p in found})]
python_time = time.time() - started

text = assemble(os.path.join(HERE, "placement.anu"))[0]
Parser(text).program()
with tempfile.TemporaryDirectory() as folder:
    binary, message = core.build(text, folder)
    if not binary:
        sys.exit(message)
    started = time.time()
    code, out, err = core.run(binary, " ".join(map(str, given)).encode(), timeout=300)
    core_time = time.time() - started
got = out.decode().split("\n")[:-1]
if code or got != expected:
    sys.exit(f"Mismatch (exit code {code}): {err}\nactual:   {got}\nexpected: {expected}")
print(f"Matches original: {len(expected)} output lines; core {core_time:.2f}s, Python {python_time:.2f}s")
