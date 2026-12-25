#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Матриця тестів §10 профілю Rattle-W0 проти еталонного інтерпретатора.

Кожен тест пише окремий .w0-файл у тимчасовому каталозі, запускає w0.py
як окремий процес і перевіряє код виходу та повідомлення. Тести 4, 5, 8
перевіряють головне: недоведене не стає доведеним мовчки.
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
W0 = os.path.join(HERE, "w0.py")

CASES: list[tuple[str, str, str, dict]] = []


def case(name: str, mode: str, source: str, **expect) -> None:
    CASES.append((name, mode, source, expect))


MINIMAL = """MODULE Tiny;
PROCEDURE Main;
BEGIN
END Main;
END Tiny.
"""

case("1. мінімальна програма", "check", MINIMAL, code=0)

case("2. неявне INTEGER -> BYTE", "check", """MODULE Conv;
VAR b: BYTE; i: INTEGER;
PROCEDURE Main;
BEGIN
  b := i
END Main;
END Conv.
""", code=1, stderr="T1")

case("3. читання невизначеної локальної", "check", """MODULE Undef;
VAR g: INTEGER;
PROCEDURE Main;
VAR x: INTEGER;
BEGIN
  g := x
END Main;
END Undef.
""", code=1, stderr="невизначеної локальної")

case("4. індекс за межею без доведення", "run", """MODULE Bounds;
VAR a: ARRAY 3 OF INTEGER;
PROCEDURE Main;
VAR i: INTEGER;
BEGIN
  i := 5;
  a[i] := 1
END Main;
END Bounds.
""", code=2, stderr="межа масиву")

case("5. розіменування NIL без доведення", "run", """MODULE NilDeref;
TYPE Node = RECORD v: INTEGER END;
VAR p: POINTER TO Node;
PROCEDURE Main;
BEGIN
  p^.v := 1
END Main;
END NilDeref.
""", code=2, stderr="NIL")

case("6. неекспортоване ім'я іншого модуля", "check", """MODULE Consumer;
IMPORT Util;
VAR g: INTEGER;
PROCEDURE Main;
BEGIN
  g := Util.secret
END Main;
END Consumer.
""", code=1, stderr="T7", extra={"Util.w0": """MODULE Util;
VAR secret: INTEGER;
EXPORT VAR shown: INTEGER;
END Util.
"""})

case("7. контракт слабший за тіло", "run", """MODULE Weak;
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
END Weak.
""", code=2, stderr="ENSURES")

case("8. цикл з ENSURES без інваріанта", "check", """MODULE LoopSum;
PROCEDURE Sum(n: INTEGER) RETURNS INTEGER;
ENSURES result >= 0;
VAR i: INTEGER;
BEGIN
  result := 0;
  FOR i := 1 TO n DO
    result := result + i
  END
END Sum;
PROCEDURE Main;
VAR z: INTEGER;
BEGIN
  z := Sum(3)
END Main;
END LoopSum.
""", code=0, stdout="відкрите зобов'язання")

case("9. SYSTEM.ADR локальної змінної", "run", """MODULE Addr;
VAR g: INTEGER;
PROCEDURE Main;
VAR x: INTEGER;
BEGIN
  x := 1;
  g := SYSTEM.GET(SYSTEM.ADR(x))
END Main;
END Addr.
""", code=2, stderr="ADR")

case("11. конструкція поза W0 (MACRO)", "check", """MODULE Macro;
MACRO twice(x) = x + x;
PROCEDURE Main;
BEGIN
END Main;
END Macro.
""", code=3, stderr="поза W0: MACRO")

SANITY = """MODULE Sanity;
VAR total: INTEGER;

PROCEDURE Add(n: INTEGER);
REQUIRES n >= 0
ENSURES total >= n;
BEGIN
  total := total + n
END Add;

PROCEDURE Main;
VAR i: INTEGER;
BEGIN
  total := 0;
  FOR i := 1 TO 4 DO
    Add(i)
  END;
  SYSTEM.WRITELN(total)
END Main;
END Sanity.
"""

case("13. санітарний прогін: FOR + контракти + SYSTEM.WRITELN", "run", SANITY,
     code=0, stdout="10")


def run(cmd: list[str], cwd: str) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=60)


def main() -> int:
    failures = 0
    total_time = 0.0
    with tempfile.TemporaryDirectory() as tmp:
        for name, mode, source, expect in CASES:
            extra = expect.get("extra", {})
            main_path = os.path.join(tmp, "Main.w0")
            for fname, text in extra.items():
                with open(os.path.join(tmp, fname), "w", encoding="utf-8") as handle:
                    handle.write(text)
            with open(main_path, "w", encoding="utf-8") as handle:
                handle.write(source)
            started = time.perf_counter()
            result = run([sys.executable, W0, mode, main_path], tmp)
            elapsed = time.perf_counter() - started
            total_time += elapsed
            problems = []
            if result.returncode != expect.get("code", 0):
                problems.append(f"код {result.returncode} замість {expect.get('code')}")
            if "stderr" in expect and expect["stderr"] not in result.stderr:
                problems.append(f"у stderr немає {expect['stderr']!r}")
            if "stdout" in expect and expect["stdout"] not in result.stdout:
                problems.append(f"у stdout немає {expect['stdout']!r}")
            if problems:
                failures += 1
                print(f"FAIL {name}: {'; '.join(problems)}")
                print(f"     stdout: {result.stdout.strip()[:200]}")
                print(f"     stderr: {result.stderr.strip()[:200]}")
            else:
                print(f"PASS {name} ({elapsed * 1000:.0f} мс)")

        # Тест 10: детерміноване збирання -- два однакові прогони dump
        path = os.path.join(tmp, "Tiny.w0")
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(MINIMAL)
        first = run([sys.executable, W0, "dump", path], tmp)
        second = run([sys.executable, W0, "dump", path], tmp)
        if first.returncode == 0 and first.stdout == second.stdout:
            print("PASS 10. два прогони dump дають побайтно однаковий IR")
        else:
            failures += 1
            print("FAIL 10. IR не детермінований")

        # Тест 12: час перевірки зафіксовано
        started = time.perf_counter()
        run([sys.executable, W0, "check", path], tmp)
        check_ms = (time.perf_counter() - started) * 1000
        print(f"INFO 12. час перевірки мінімального модуля: {check_ms:.0f} мс "
              f"(усього тестів: {total_time * 1000:.0f} мс)")

    print(f"\n{'FAIL' if failures else 'OK'}: провалено {failures} з {len(CASES) + 1} тестів")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
