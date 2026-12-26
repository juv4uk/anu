#!/usr/bin/env python3
"""Compare the reference core checker (core_check.py) with the checker written in the core.

    verify.py PATH_TO_BUILT_CHECKER [NUMBER_OF_MUTATIONS]

Both checkers must accept and reject the same inputs and report the same line.
"""
import glob
import os
import random
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
from core_check import TOKEN, Outside, Parser, load_grammar  # noqa: E402


def reference(text):
    try:
        Parser(text).program()
        return "accepted"
    except Outside as error:
        return "рядок " + str(error).split(":")[0]
    except RecursionError:
        return "надто глибоко"


def own(binary, text):
    out = subprocess.run([binary], input=text.encode(), capture_output=True, timeout=20)
    answer = out.stdout.decode().strip()
    if answer == "accepted":
        return answer
    found = re.match(r"outside core, line (\d+)", answer)
    return f"рядок {found[1]}" if found else f"аварія {out.returncode}: {out.stderr.decode()[:100]}"


def spoil(text, rng):
    tokens = [m for m in TOKEN.finditer(text) if m.lastgroup != "skip"]
    token, other = rng.choice(tokens), rng.choice(tokens)
    start, end = token.span()
    how = rng.randrange(4)
    new = ["", token.group() + " " + token.group(), other.group(), token.group() + " " + other.group()][how]
    return text[:start] + new + text[end:]


def generate(node, rules, rng, depth, records=True):
    """Generate a random token sequence allowed by the grammar."""
    what = node[0]
    if what == "sign":
        return [node[1]]
    if what == "kind":
        return [{"NAME": "a", "STRING": '"s"', "NUMBER": "7", "BYTES": 'b"q"', "BYTE": "b'q'"}[node[1]]]
    if what == "rule":
        if node[1] == "def":
            return ["a"]
        if node[1] == "ref":
            return ["main"]
        return generate(rules[node[1]], rules, rng, depth + 1, records)
    if what == "records":
        return generate(node[2], rules, rng, depth, node[1])
    if what == "choice":
        options = [o for o in node[1] if records or o != ("rule", "record")]
        if depth > 7:
            return generate(min(options, key=lambda o: cost(o, rules, ())), rules, rng, depth, records)
        return generate(rng.choice(options), rules, rng, depth, records)
    if what == "option":
        return generate(node[1], rules, rng, depth, records) if depth < 8 and rng.random() < 0.5 else []
    if what == "repeat":
        count = rng.choice([0, 0, 1, 2]) if depth < 7 else 0
        return [t for _ in range(count) for t in generate(node[1], rules, rng, depth + 1, records)]
    return [t for item in node[1] for t in generate(item, rules, rng, depth, records)]


def cost(node, rules, seen):
    """Return the minimum number of rules needed to finish this branch."""
    what = node[0]
    if what in ("sign", "kind"):
        return 1
    if what in ("option", "repeat"):
        return 0
    if what == "records":
        return cost(node[2], rules, seen)
    if what == "choice":
        return min(cost(o, rules, seen) for o in node[1])
    if what == "sequence":
        return sum(cost(o, rules, seen) for o in node[1])
    if node[1] in seen:
        return 10**6
    return 1 + cost(rules[node[1]], rules, seen + (node[1],))



def display_result(value):
    """Translate internal comparison labels before printing a failure."""
    return (str(value).replace("надто глибоко", "too deeply nested")
            .replace("рядок ", "line ").replace("аварія", "crash"))


def display_source(value):
    """Escape localized source text in failure snippets."""
    value = str(value)
    return value.encode("unicode_escape").decode("ascii") if re.search(r"[\u0400-\u04FF]", value) else value


def main():
    binary, count = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 3000
    sys.setrecursionlimit(20000)
    files = sorted(glob.glob(os.path.join(ROOT, "tests", "core", "*.anu")) + glob.glob(os.path.join(HERE, "core", "forbidden", "*.anu")))
    texts = [open(f, encoding="utf-8").read() for f in files]
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 2026
    print(f"Random seed: {seed}")
    rng = random.Random(seed)
    rules = load_grammar()
    generated = []
    while len(generated) < count:
        text = " ".join(generate(rules["program"], rules, rng, 0)) + " fn main ( ) { }"
        if len(text) < 4000:
            generated.append(text)
    cases = texts + [spoil(rng.choice(texts), rng) for _ in range(count)] + generated
    differ, lines_differ, accepted, refused_generated = [], 0, 0, []
    for index, text in enumerate(cases):
        a, b = reference(text), own(binary, text)
        accepted += a == "accepted"
        if index >= len(cases) - len(generated) and a != "accepted":
            refused_generated.append((a, b, text))
        if (a == "accepted") != (b == "accepted") or b.startswith("аварія"):
            differ.append((a, b, text))
        else:
            lines_differ += a != b
    print(f"Compared {len(cases)} cases ({len(generated)} generated from the grammar); reference accepted {accepted}.")
    print(f"Verdict mismatches: {len(differ)}; line-number-only differences: {lines_differ}; "
          f"generated cases rejected: {len(refused_generated)}.")
    for a, b, text in (differ + refused_generated)[:5]:
        print(f"--- reference: {display_result(a)} | core checker: {display_result(b)}\n    {display_source(text[:300])}")
    sys.exit(1 if differ or refused_generated else 0)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    main()
