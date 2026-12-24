#!/usr/bin/env python3
"""Програма ядра -> крейт, який Rattle може довести.

    dokaz.py            згенерувати крейти для всіх dokazy/*/yadro.rt

Правила перекладу, і більше нічого:
  * кожна процедура стає #[total] (не панікує й завершується);
  * assert! на самому початку процедури стають вимогами requires;
  * assert! прямо перед єдиним `return імʼя;` в кінці стають обіцянками ensures:
    їх доводять тут, а той, хто кличе, ними користується;
  * fn main не доводиться (він друкує).
"""
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from core import for_rattle  # noqa: E402
from core_check import Parser, assemble, lex  # noqa: E402

LEMMAS = "mod proofs {𝓁} where\npub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n"
CLOSE = {"(": ")", "[": "]", "{": "}"}


def matching(tokens, i):
    """Номер дужки, що закриває tokens[i]."""
    depth, opening = 0, tokens[i][0]
    while True:
        depth += {opening: 1, CLOSE[opening]: -1}.get(tokens[i][0], 0)
        if not depth:
            return i
        i += 1


def clauses(condition, unsigned):
    """Умова Rust -> умови контракту. У мові контрактів нема != <= >= > ==, а && - це дві умови."""
    for part in (p.strip() for p in condition.split("&&")):
        compare = re.fullmatch(r"([^<>=!|]+?)\s*(==|<=|>=|!=|<|>)\s*([^<>=!|]+)", part)
        if not compare:
            yield part  # чого не вмію перекласти, те відхилить сам Rattle з поясненням
            continue
        left, sign, right = compare.groups()
        if sign == "!=" and right == "0" and left in unsigned:
            yield f"0 < {left}"
        elif sign == "!=":
            yield part
        elif sign == "==":
            yield f"{left} ≡ {right}"
        elif sign == "<=":
            yield f"{left} ≤ {right}"
        elif sign == ">=":
            yield f"{right} ≤ {left}"
        elif sign == ">":
            yield f"{right} < {left}"
        else:
            yield part


def condition_of(source, tokens, i):
    """Умова assert!, що починається в tokens[i], і номер першого знака після неї."""
    close = matching(tokens, i + 2)
    return source[tokens[i + 2][1] + 1:tokens[close][1]].strip(), close + 2  # ")" та ";"


def promises(source, tokens, start, end, unsigned):
    """Обіцянки: assert! поспіль перед єдиним `return імʼя;` в кінці тіла tokens[start:end]."""
    words = [t[0] for t in tokens[start:end]]
    if words.count("return") != 1 or words[-3:-2] != ["return"] or "result" in words:
        return []
    name, at = words[-2], end - 3
    if not re.fullmatch(r"[A-Za-z_]\w*", name):
        return []
    ends = {}  # де кінчається assert! -> його умова й де він починається
    for i in range(start, end - 3):
        if [t[0] for t in tokens[i:i + 3]] == ["assert", "!", "("]:
            condition, after = condition_of(source, tokens, i)
            ends[after] = (i, condition)
    found = []
    while at in ends:
        at, condition = ends[at]
        found = list(clauses(re.sub(rf"\b{name}\b", "result", condition), unsigned)) + found
    return found


def translate(source):
    Parser(source).program()  # перекладаємо лише те, що є в ядрі
    source = for_rattle(source)  # спершу це: далі з'являться знаки, яких ядро не знає
    starts = [0] + [m.end() for m in re.finditer("\n", source)]
    tokens = [(text, starts[line - 1] + column - 1) for _, text, line, column in lex(source)[:-1]]
    edits = []  # (звідки, докуди, чим)
    for i, (text, at) in enumerate(tokens):
        if text != "fn" or tokens[i + 1][0] == "(":
            continue
        first = i - 1 if i and tokens[i - 1][0] == "pub" else i
        body = matching(tokens, i + 2)  # дужки параметрів
        while tokens[body][0] != "{":
            body = matching(tokens, body) + 1 if tokens[body][0] == "[" else body + 1
        end = matching(tokens, body)
        if tokens[i + 1][0] == "main":
            edits.append((tokens[first][1], tokens[end][1] + 1, ""))
            continue
        unsigned = {tokens[k][0] for k in range(i + 3, body - 2)
                    if tokens[k + 1][0] == ":" and re.fullmatch(r"u(8|16|32|64|size)", tokens[k + 2][0])}
        requires, j = "", body + 1
        while [t[0] for t in tokens[j:j + 3]] == ["assert", "!", "("]:
            condition, j = condition_of(source, tokens, j)
            requires += "".join(f"    requires {{ {clause} }}\n" for clause in clauses(condition, unsigned))
        if tokens[body - 2][0] == "->" and re.fullmatch(r"u(8|16|32|64|size)", tokens[body - 1][0]):
            unsigned |= {"result"}
        requires += "".join(f"    ensures {{ {clause} }}\n" for clause in promises(source, tokens, j, end, unsigned))
        edits.append((tokens[first][1], tokens[first][1], "#[total]\n"))
        if requires:
            edits.append((tokens[body][1], tokens[body][1], "\n" + requires))
    for start, end, new in sorted(edits, reverse=True):
        source = source[:start] + new + source[end:]
    return source


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as target:
        target.write(text)


def main():
    for path in sorted(glob.glob(os.path.join(HERE, "dokazy", "*", "yadro.rt"))):
        folder = os.path.dirname(path)
        name = os.path.basename(folder)
        write(os.path.join(folder, "src", "lib.rt"), translate(assemble(path)[0]))
        write(os.path.join(folder, "BUILD.bazel"),
              f'load("//bazel:rules.bzl", "rattle_library")\n\nrattle_library(\n    name = "{name}",\n)\n')
        write(os.path.join(folder, "proofs", "Lib.antt"), LEMMAS)
        print(f"перекладено {name}")


if __name__ == "__main__":
    main()
