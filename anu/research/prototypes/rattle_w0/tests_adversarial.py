#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Adversarial-набір для еталона Rattle-W0.

Кожен сценарій — спроба змусити реалізацію тихо відхилитися від профілю:
межа циклу, аліасинг, контракт, визначеність, видимість модуля, межа масиву
через VAR-параметр, чутливість IR до тексту, розрізнення категорій відмови,
межа SYSTEM.ADR.

Рівень доказової сили: `builder` -- оракул із профілю W0, **не** conformance
мови core0. Пропуск, crash і невідомий результат не зараховуються як
проходження.

Відображення на категорії ризику з docs/language/CORE0-CONFORMANCE-MATRIX:

| Сценарій тут | Категорія core0 | Стан |
|---|---|---|
| A1 | T-ADV1 тиха трансляція межі FOR | техніка є, але W0 не має канонічного IR core0 |
| A2 | T-ADV8 аліасинг | техніка є |
| A3 | T-ADV5 невідповідний контракт | техніка є (код 2, без TRAP-кодів core0) |
| A4 | розв'язання імен і визначеність | техніка є |
| A5, A6 | T-ADV2 видимість імені | техніка є |
| A7 | T-ADV4 вихід за межі масиву | техніка є |
| A8 | межа SYSTEM.ADR | техніка є |
| A9a-c | класифікація відмов | техніка є |
| A10 | T-ADV12 детермінізм IR | техніка є (sha256) |
| A11 | пропуск не є успіхом | техніка є |
| -- | T-ADV3 переповнення | **не покрито**: W0 не перевіряє переповнення |
| -- | T-ADV9 укорочення логіки | **не покрито** |
| -- | T-ADV10 копіювання агрегатів | **не покрито**: W0 не має копіювання масиву |
| -- | T-ADV11 розмір і вирівнювання | **не покрито**: W0 не має ABI-профілю |
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
W0 = os.path.join(HERE, "w0.py")

CASES: list[dict] = []


def case(name: str, mode: str, source: str, **expect) -> None:
    CASES.append({"name": name, "mode": mode, "source": source, "expect": expect})


# 1. FOR: межа обчислюється один раз до входу, навіть якщо тіло змінює n.
case("A1. FOR не перечитує межу в тілі", "run", """MODULE ForBound;
VAR n: INTEGER; total: INTEGER;
PROCEDURE Main;
VAR i: INTEGER;
BEGIN
  n := 3;
  total := 0;
  FOR i := 1 TO n DO
    total := total + i;
    n := 100
  END;
  SYSTEM.WRITELN(total)
END Main;
END ForBound.
""", code=0, stdout="6")

# 2. Аліасинг двох VAR-параметрів на одній змінній: ефекти зліва направо.
case("A2. аліасинг P(a, a): останній запис перемагає", "run", """MODULE Alias;
VAR a: INTEGER;
PROCEDURE P(VAR x: INTEGER; VAR y: INTEGER);
BEGIN
  x := 1;
  y := 2
END P;
PROCEDURE Main;
BEGIN
  a := 0;
  P(a, a);
  SYSTEM.WRITELN(a)
END Main;
END Alias.
""", code=0, stdout="2")

# 3. Контракт, слабший за тіло: ENSURES не можна «довести» мовчки.
case("A3. ENSURES слабший за тіло зупиняє програму", "run", """MODULE WeakEnsures;
PROCEDURE Inc(VAR x: INTEGER);
REQUIRES x >= 0
ENSURES x >= 2;
BEGIN
  x := x + 1
END Inc;
PROCEDURE Main;
VAR v: INTEGER;
BEGIN
  v := 0;
  Inc(v)
END Main;
END WeakEnsures.
""", code=2, stderr="ENSURES")

# 4. Визначеність: читання локальної до присвоєння — відмова, не нуль.
case("A4. читання локальної до присвоєння", "check", """MODULE Definite;
VAR g: INTEGER;
PROCEDURE Main;
VAR x: INTEGER;
BEGIN
  g := x
END Main;
END Definite.
""", code=1, stderr="невизначеної локальної")

# 5. Видимість модуля: експортоване видно, неекспортоване — ні.
case("A5. експортоване ім'я видно з іншого модуля", "check", """MODULE User2;
IMPORT Util2;
VAR g: INTEGER;
PROCEDURE Main;
BEGIN
  g := Util2.shown
END Main;
END User2.
""", code=0, extra={"Util2.w0": """MODULE Util2;
EXPORT VAR shown: INTEGER;
VAR hidden: INTEGER;
END Util2.
"""})

case("A6. неекспортоване ім'я невидиме", "check", """MODULE User3;
IMPORT Util3;
VAR g: INTEGER;
PROCEDURE Main;
BEGIN
  g := Util3.hidden
END Main;
END User3.
""", code=1, stderr="T7", extra={"Util3.w0": """MODULE Util3;
EXPORT VAR shown: INTEGER;
VAR hidden: INTEGER;
END Util3.
"""})

# 7. Межа масиву через VAR-параметр: перевірка не зникає при передачі.
case("A7. межа масиву через VAR-параметр", "run", """MODULE BoundsVar;
VAR data: ARRAY 2 OF INTEGER;
PROCEDURE Set(VAR a: ARRAY 2 OF INTEGER; i: INTEGER);
BEGIN
  a[i] := 7
END Set;
PROCEDURE Main;
BEGIN
  Set(data, 2)
END Main;
END BoundsVar.
""", code=2, stderr="межа масиву")

# 8. Межа SYSTEM.ADR: локальна змінна заборонена, модульна дозволена.
case("A8. SYSTEM.ADR модульної змінної дозволено", "run", """MODULE AddrOk;
VAR g: INTEGER;
PROCEDURE Main;
BEGIN
  g := 5;
  g := SYSTEM.GET(SYSTEM.ADR(g));
  SYSTEM.WRITELN(g)
END Main;
END AddrOk.
""", code=0, stdout="5")

# 9. Розрізнення категорій відмови: тип (1), зобов'язання (2), поза W0 (3).
case("A9a. категорія: тип", "check", """MODULE CatType;
VAR b: BYTE; i: INTEGER;
PROCEDURE Main;
BEGIN
  b := i
END Main;
END CatType.
""", code=1)

case("A9b. категорія: зобов'язання", "run", """MODULE CatObl;
VAR a: ARRAY 1 OF INTEGER;
PROCEDURE Main;
BEGIN
  a[1] := 0
END Main;
END CatObl.
""", code=2)

case("A9c. категорія: поза профілем", "check", """MODULE CatOut;
PROCEDURE Main;
BEGIN
END Main;
END CatOut.
""", code=3, prefix="MACRO m = 1;\n")


def run(cmd: list[str], cwd: str) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=60)


def main() -> int:
    failures = 0
    with tempfile.TemporaryDirectory() as tmp:
        for item in CASES:
            expect = item["expect"]
            source = expect.get("prefix", "") + item["source"]
            path = os.path.join(tmp, "Main.w0")
            for fname, text in expect.get("extra", {}).items():
                with open(os.path.join(tmp, fname), "w", encoding="utf-8") as handle:
                    handle.write(text)
            with open(path, "w", encoding="utf-8") as handle:
                handle.write(source)
            result = run([sys.executable, W0, item["mode"], path], tmp)
            problems = []
            if result.returncode != expect.get("code", 0):
                problems.append(f"код {result.returncode} замість {expect.get('code')}")
            if "stderr" in expect and expect["stderr"] not in result.stderr:
                problems.append(f"у stderr немає {expect['stderr']!r}")
            if "stdout" in expect and expect["stdout"] not in result.stdout:
                problems.append(f"у stdout немає {expect['stdout']!r}")
            if problems:
                failures += 1
                print(f"FAIL {item['name']}: {'; '.join(problems)}")
                print(f"     stdout: {result.stdout.strip()[:200]}")
                print(f"     stderr: {result.stderr.strip()[:200]}")
            else:
                print(f"PASS {item['name']}")

        # A10. IR чутливий до тексту: одна змінена константа змінює хеш.
        first = """MODULE Ir1;
VAR g: INTEGER;
PROCEDURE Main;
BEGIN
  g := 1
END Main;
END Ir1.
"""
        second = first.replace("g := 1", "g := 2")
        p1 = os.path.join(tmp, "Ir1.w0")
        p2 = os.path.join(tmp, "Ir2.w0")
        with open(p1, "w", encoding="utf-8") as handle:
            handle.write(first)
        with open(p2, "w", encoding="utf-8") as handle:
            handle.write(second)
        d1 = run([sys.executable, W0, "dump", p1], tmp)
        d2 = run([sys.executable, W0, "dump", p2], tmp)
        if d1.stdout == d2.stdout or "ir-sha256" not in d1.stdout:
            failures += 1
            print("FAIL A10. IR не відрізняє різні програми")
        else:
            print("PASS A10. IR відрізняє різні програми (різний sha256)")

        # A11. Пропуск не існує: режим без перевірок не оголошено.
        result = run([sys.executable, W0, "nocheck", p1], tmp)
        if result.returncode == 0:
            failures += 1
            print("FAIL A11. невідомий режим дав код 0")
        else:
            print("PASS A11. невідомий режим не зараховується як успіх")

    total = len(CASES) + 2
    print(f"\n{'FAIL' if failures else 'OK'}: провалено {failures} з {total} сценаріїв")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
