#!/usr/bin/env python3
"""Звірка двох перевірників ядра: еталона (core_check.py) і написаного ядром.

    zvirka.py шлях-до-зібраного-перевірника [кількість зіпсованих варіантів]

Обидва мають однаково приймати чи відхиляти й називати той самий рядок.
"""
import glob
import os
import random
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from core_check import TOKEN, Outside, Parser  # noqa: E402


def reference(text):
    try:
        Parser(text).program()
        return "прийнято"
    except Outside as error:
        return "рядок " + str(error).split(":")[0]
    except RecursionError:
        return "надто глибоко"


def own(binary, text):
    out = subprocess.run([binary], input=text.encode(), capture_output=True, timeout=20)
    answer = out.stdout.decode().strip()
    if answer == "прийнято":
        return answer
    found = re.match(r"поза ядром, рядок (\d+)", answer)
    return f"рядок {found[1]}" if found else f"аварія {out.returncode}: {out.stderr.decode()[:100]}"


def spoil(text, rng):
    tokens = [m for m in TOKEN.finditer(text) if m.lastgroup != "skip"]
    token, other = rng.choice(tokens), rng.choice(tokens)
    start, end = token.span()
    how = rng.randrange(4)
    new = ["", token.group() + " " + token.group(), other.group(), token.group() + " " + other.group()][how]
    return text[:start] + new + text[end:]


def main():
    binary, count = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 3000
    files = sorted(glob.glob(os.path.join(HERE, "core", "*.rt")) + glob.glob(os.path.join(HERE, "core", "zaboroneno", "*.rt")))
    texts = [open(f, encoding="utf-8").read() for f in files]
    rng = random.Random(2026)
    cases = texts + [spoil(rng.choice(texts), rng) for _ in range(count)]
    differ, accepted = [], 0
    for text in cases:
        a, b = reference(text), own(binary, text)
        accepted += a == "прийнято"
        if a != b:
            differ.append((a, b, text))
    print(f"звірено {len(cases)}, еталон прийняв {accepted}, розбіжностей {len(differ)}")
    for a, b, text in differ[:5]:
        print(f"--- еталон: {a} | ядро: {b}")
        lines = text.split("\n")
        number = re.search(r"\d+", a + " " + b)
        if number:
            print("    " + lines[int(number[0]) - 1][:120])
    sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
