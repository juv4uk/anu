"""Independent maze judge: judge.py maze.rt."""
import os
import random
import sys
import tempfile
from collections import deque

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tools"))
import core  # noqa: E402
from core_check import assemble  # noqa: E402


def distance(rows, open_):
    at = {rows[y][x]: (y, x) for y in range(len(rows)) for x in range(len(rows[0])) if rows[y][x] in "SE"}
    seen, queue = {at["S"]: 0}, deque([at["S"]])
    while queue:
        y, x = queue.popleft()
        for n in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)):
            if 0 <= n[0] < len(rows) and 0 <= n[1] < len(rows[0]) and n not in seen and rows[n[0]][n[1]] in open_:
                seen[n] = seen[(y, x)] + 1
                queue.append(n)
    return seen.get(at["E"])


def maze(rng, h, w, wall):
    cells = ["#" if rng.random() < wall else "." for _ in range(h * w)]
    s, e = rng.sample(range(h * w), 2)
    cells[s], cells[e] = "S", "E"
    return ["".join(cells[i * w:(i + 1) * w]) for i in range(h)]


def serpentine(h, w):
    rows = [["."] * w if y % 2 == 0 else ["#"] * w for y in range(h)]
    for y in range(1, h, 2):
        rows[y][w - 1 if y % 4 == 1 else 0] = "."
    rows[0][0] = "S"
    rows[h - 1 - (h - 1) % 2][w // 2] = "E"
    return ["".join(r) for r in rows]


def verdict(rows, out):
    best = distance(rows, ".E")
    lines = out.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    if best is None:
        return lines == ["нема шляху"]
    if not lines or lines[0] != str(best) or len(lines) != len(rows) + 1:
        return False
    got = lines[1:]
    stars = 0
    for a, b in zip(rows, got):
        if len(a) != len(b) or any(p != q and not (p == "." and q == "*") for p, q in zip(a, b)):
            return False
        stars += b.count("*")
    return stars == best - 1 and distance(got, "*E") == best


def main():
    rng = random.Random(7)
    cases = [["SE"], ["S#E"], ["S", ".", "E"], serpentine(100, 100), serpentine(99, 100),
             ["S" + "." * 99] + ["." * 100] * 98 + ["." * 99 + "E"]]
    cases += [maze(rng, rng.randint(1, 8), rng.randint(2, 8), rng.choice([0.1, 0.3, 0.5])) for _ in range(200)]
    cases += [maze(rng, 100, 100, 0.25) for _ in range(5)]
    with tempfile.TemporaryDirectory() as folder:
        binary, message = core.build(assemble(sys.argv[1])[0], folder)
        if not binary:
            sys.exit("Program did not compile: " + message[:500])
        bad = []
        for i, rows in enumerate(cases):
            text = "\n".join(rows) + ("\n" if i % 2 else "")
            code, out, err = core.run(binary, text.encode(), timeout=20)
            if code != 0 or not verdict(rows, out.decode("utf-8", "replace").replace("\r\n", "\n")):
                bad.append((i, code, rows[:4], out[:80], err[-200:]))
    print(f"Passed {len(cases) - len(bad)} of {len(cases)} cases")
    for item in bad[:4]:
        print(item)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
