#!/usr/bin/env python3
"""Compare placer.anu with the original SENS implementation at sens/experiments/function-placement/placer_top.py.

    verify.py [PATH_TO_SENS]     default: next to the Anu repository

The original implementation reads lib/*.lisp. The core program receives the
numeric input and computes the placements.
"""
import collections
import contextlib
import io
import os
import sys
import tempfile
import time
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(HERE)), "tools"))
import core  # noqa: E402
from core_check import Parser, assemble  # noqa: E402

SENS = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "..", "..", "..", "sens")
sys.path.insert(0, os.path.join(SENS, "experiments", "function-placement"))
sys.dont_write_bytecode = True
import placer_top  # noqa: E402

bodies, _, uses, _ = placer_top.collect()
d3 = sorted(placer_top.D3, key=placer_top.D3.get)
names = d3 + sorted(bodies)
number = {name: i for i, name in enumerate(names)}
given = [len(names)] + [uses[n] for n in names[8:]]
for name in names[8:]:
    found = collections.Counter()
    placer_top.references(bodies[name], frozenset(), found)
    inside = sorted(number[n] for n in found if n != name and n in number)
    given += [len(inside), *inside]
data = " ".join(map(str, given)).encode()

with tempfile.TemporaryDirectory() as folder:
    placer_top.OUT = Path(folder) / "top.tsv"
    started = time.time()
    with contextlib.redirect_stdout(io.StringIO()):
        placer_top.main()
    python_time = time.time() - started
    expected = {}
    for line in placer_top.OUT.read_text(encoding="utf-8").splitlines()[1:]:
        code, _, name = line.split("\t")[:3]
        expected[name] = code

    text = assemble(os.path.join(HERE, "placer.anu"))[0]
    Parser(text).program()
    binary, message = core.build(text, folder)
    if not binary:
        sys.exit(message)
    started = time.time()
    status, out, err = core.run(binary, data, timeout=600)
    core_time = time.time() - started
if status:
    sys.exit(f"Rattle exited with status {status}: {err}")
got = {}
for name, line in zip(names[8:], out.decode().split("\n")):
    width, code = map(int, line.split())
    got[name] = format(code, f"0{width}b")
wrong = [n for n in expected if got.get(n) != expected[n]]
if wrong or len(got) != len(expected):
    example = [(n, got.get(n), expected[n]) for n in wrong[:5]]
    sys.exit(f"Mismatch: {len(wrong)} of {len(expected)} functions; examples (name, actual, expected): {example}")
print(f"Matches original: {len(expected)} of {len(expected)} functions; input {len(data)} bytes; "
      f"core {core_time:.2f}s, Python {python_time:.2f}s (excluding library reads)")
