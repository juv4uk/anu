#!/usr/bin/env python3
"""Програма ядра -> крейт, який Rattle може довести.

    dokaz.py            згенерувати крейти для всіх dokazy/*/yadro.rt

Правила перекладу, і більше нічого:
  * кожна процедура стає #[total] (не панікує й завершується);
  * assert! на самому початку процедури стають вимогами requires;
  * assert! прямо перед єдиним `return імʼя;` в кінці стають обіцянками ensures:
    їх доводять тут, а той, хто кличе, ними користується;
  * fn main не доводиться (він друкує);
  * для лічильного циклу `while i < МЕЖА { ...; i += 1; }` пишеться міра
    МЕЖА - i та інваріант: перший assert! тіла циклу, а без нього i ≤ МЕЖА.
    Інваріант один, бо "і" тут з Prelude не взяти. Вигадане
    перекладачем Rattle теж перевіряє, тож хибного так не довести.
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


def invariant_of(source, tokens, start, end):
    """(лічильник, інваріант, міра) єдиного лічильного циклу в тілі, або None."""
    loops = [i for i in range(start, end) if tokens[i][0] == "while"]
    if len(loops) != 1:
        return None
    i = loops[0]
    counter, sign, bound, brace = (tokens[i + k][0] for k in (1, 2, 3, 4))
    if sign != "<" or brace != "{":
        return None
    close = matching(tokens, i + 4)
    step = [t[0] for t in tokens[close - 4:close]]
    if step[:2] != [counter, "+="] or not re.fullmatch(r"1(u\w+)?", step[2]):
        return None

    def term(word):
        number = re.fullmatch(r"(\d+)(u\w+|i\w+)?", word)
        return number[1] if number else f"now.{word}" if re.fullmatch(r"[A-Za-z_]\w*", word) else None

    low, high = term(counter), term(bound)
    if not low or not high:
        return None
    invariant, j = f"{low} ≤ {high}", i + 5
    if [t[0] for t in tokens[j:j + 3]] == ["assert", "!", "("]:
        condition, _ = condition_of(source, tokens, j)
        simple = re.fullmatch(r"(\w+)\s*(<=|<)\s*(\w+)", condition)
        if simple and term(simple[1]) and term(simple[3]):
            invariant = f"{term(simple[1])} {'≤' if simple[2] == '<=' else '<'} {term(simple[3])}"
    return counter, invariant, f"{high} - {low}"


def invariants(name, found):
    """Файл proofs/Invariants.antt крейта name: {функція: (лічильник, інваріант, міра)}."""
    text = ("from RattleGenerated.Prelude use ThisTarget\n"
            "mod invariants ⦃this_target : ThisTarget⦄ where\n\n"
            f"from Rattle.{name}.crate.given use " + ", ".join(f"{f}-given" for f in found) + "\n"
            "from RattleGenerated.Prelude use ℕ, ◌≤◌, ◌<◌, ◌-◌\n")
    for function, (counter, invariant, measure) in found.items():
        text += (f"\nabbrev pub {function} {{𝓁}} : {function}-given {{𝓁, _}}\n{function} = record {{\n"
                 f"  loop-{counter} = λ now. {invariant};\n"
                 f"  loop-{counter}-measure = λ now. {measure};\n}}\n")
    return text


def translate(source, found=None):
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
        loop = invariant_of(source, tokens, body, end)
        if loop and found is not None:
            found[tokens[i + 1][0]] = loop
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
        found = {}
        write(os.path.join(folder, "src", "lib.rt"), translate(assemble(path)[0], found))
        written = os.path.join(folder, "proofs", "Invariants.antt")
        if found:
            write(written, invariants(name, found))
        elif os.path.exists(written):
            os.remove(written)
        write(os.path.join(folder, "BUILD.bazel"),
              f'load("//bazel:rules.bzl", "rattle_library")\n\nrattle_library(\n    name = "{name}",\n)\n')
        write(os.path.join(folder, "proofs", "Lib.antt"), LEMMAS)
        print(f"перекладено {name}")


if __name__ == "__main__":
    main()
