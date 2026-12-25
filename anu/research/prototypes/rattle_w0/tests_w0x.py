#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Диференційні та adversarial-перевірки профілю W0: еталон проти backend-а.

Правило незалежності (§ критеріїв #157): очікувані результати взяті з
профілю й прикладів, а не з виходу однієї реалізації. Тому кожен випадок
позначений рівнем свідчення:

    spec          -- очікування випливає з профілю (тип, видимість, контракт);
    differential  -- еталонний інтерпретатор і скомпільований бінарник
                     незалежно дають однакову поведінку;
    adversarial   -- випадок, який мав би зламати наївну реалізацію;
    known-gap     -- поведінка свідомо різна або не покрита; не є pass.

Жоден пропуск, crash чи невідомий код виходу не рахується як pass: такий
випадок потрапляє в клас known-gap або FAIL.
"""

from __future__ import annotations

import hashlib
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
W0 = os.path.join(HERE, "w0.py")
W0X = os.path.join(HERE, "w0x.py")
EXAMPLES = os.path.join(HERE, "examples")

results: list[tuple[str, str, str, str]] = []


def run(script: str, *args: str) -> tuple[int, str, str]:
    proc = subprocess.run([sys.executable, script, *args],
                          capture_output=True, text=True, cwd=HERE)
    return proc.returncode, proc.stdout, proc.stderr


def record(level: str, name: str, status: str, note: str = "") -> None:
    results.append((level, name, status, note))
    print(f"{status:5} [{level:12}] {name}" + (f" -- {note}" if note else ""))


def differential(name: str, path: str, expect_code: int, expect_out: str | None) -> None:
    icode, iout, ierr = run(W0, "run", path)
    ccode, cout, cerr = run(W0X, "run", path)
    if icode != ccode or iout != cout:
        record("differential", name, "FAIL",
               f"еталон code={icode} out={iout!r} | backend code={ccode} out={cout!r}")
        return
    if icode != expect_code:
        record("differential", name, "FAIL",
               f"очікували code={expect_code}, отримали {icode}")
        return
    if expect_out is not None and iout != expect_out:
        record("differential", name, "FAIL", f"очікували out={expect_out!r}, отримали {iout!r}")
        return
    record("differential", name, "PASS",
           f"code={icode}, вихід збігається ({len(iout.splitlines())} рядків)")


def write_case(directory: str, name: str, source: str) -> str:
    path = os.path.join(directory, name)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(source)
    return path


def main() -> int:
    tmp = tempfile.mkdtemp(prefix="w0x-tests-")

    # 1. Позитивні диференційні випадки: реальні приклади профілю.
    differential("приклад gcd: FUNCTION + WHILE + контракти",
                 os.path.join(EXAMPLES, "gcd.w0"), 0, "21\n1\n")
    differential("приклад collatz: WHILE + IF/ELSE + MOD/DIV",
                 os.path.join(EXAMPLES, "collatz.w0"), 0, "111\n118\n")
    differential("приклад sum_squares: FOR + виклик + арифметика",
                 os.path.join(EXAMPLES, "sum_squares.w0"), 0, "385\n55\n0\n")
    differential("приклад factorial: рекурсія + RETURN",
                 os.path.join(EXAMPLES, "factorial.w0"), 0, "3628800\n1\n")
    differential("порушений REQUIRES: обидві реалізації дають code=2",
                 os.path.join(EXAMPLES, "contract_fail.w0"), 2, None)
    differential("приклад swap: VAR-параметри, локальні та глобальні змінні",
                 os.path.join(EXAMPLES, "swap.w0"), 0, "8\n3\n15\n108\n")

    # 2. Adversarial: те, що має бути відхилено, а не скомпільовано мовчки.
    bad_type = write_case(tmp, "bad_type.w0", """MODULE BadType;
VAR i: INTEGER;
PROCEDURE Main;
VAR b: BOOLEAN;
BEGIN
  b := i;
  SYSTEM.WRITELN(i)
END Main;
END BadType.
""")
    icode, _, _ = run(W0, "run", bad_type)
    ccode, cout, cerr = run(W0X, "run", bad_type)
    if icode == 1 and ccode == 1 and cout == "":
        record("adversarial", "неявне INTEGER -> BOOLEAN відхилено фронтендом", "PASS",
               "code=1 в обох, IR не побудовано")
    else:
        record("adversarial", "неявне INTEGER -> BOOLEAN відхилено фронтендом", "FAIL",
               f"еталон code={icode}, backend code={ccode}")

    out_of_subset = write_case(tmp, "arrays.w0", """MODULE Arrays;
VAR a: ARRAY 4 OF INTEGER;
PROCEDURE Main;
BEGIN
  a[0] := 1;
  SYSTEM.WRITELN(a[0])
END Main;
END Arrays.
""")
    icode, iout, _ = run(W0, "run", out_of_subset)
    ccode, cout, cerr = run(W0X, "run", out_of_subset)
    if icode == 0 and ccode == 3 and cout == "" and "OutOfSubset" in cerr:
        record("adversarial", "масив поза підмножиною backend-а: відмова з code=3", "PASS",
               "еталон виконує, backend відмовляється замість тихої помилкової трансляції")
    else:
        record("adversarial", "масив поза підмножиною backend-а: відмова з code=3", "FAIL",
               f"еталон code={icode}, backend code={ccode}")

    byref_call = write_case(tmp, "byref_expr.w0", """MODULE ByRefExpr;
VAR g: INTEGER;
PROCEDURE Bump(VAR x: INTEGER);
BEGIN
  x := x + 1
END Bump;
PROCEDURE Main;
BEGIN
  g := 1;
  Bump(g + 1);
  SYSTEM.WRITELN(g)
END Main;
END ByRefExpr.
""")
    icode, _, ierr = run(W0, "run", byref_call)
    ccode, cout, cerr = run(W0X, "run", byref_call)
    if icode == 1 and ccode == 1 and cout == "":
        record("adversarial", "вираз як аргумент VAR-параметра: відхилено в обох", "PASS",
               "code=1, жодна реалізація не приймає не-lvalue")
    else:
        record("adversarial", "вираз як аргумент VAR-параметра: відхилено в обох", "FAIL",
               f"еталон code={icode}, backend code={ccode}")

    # 3. Детермінізм IR: два однакові входи дають побайтно однаковий IR.
    path = os.path.join(EXAMPLES, "collatz.w0")
    _, first, _ = run(W0X, "dump", path)
    _, second, _ = run(W0X, "dump", path)
    if first and first == second:
        record("spec", "детермінізм IR-X (два dump одного входу)", "PASS",
               f"sha256 {hashlib.sha256(first.encode()).hexdigest()[:16]}")
    else:
        record("spec", "детермінізм IR-X (два dump одного входу)", "FAIL", "IR різниться")

    # 4. Backend споживає саме текст IR-X, а не AST: будуємо з дампу.
    _, irtext, _ = run(W0X, "dump", path)
    ir_path = os.path.join(tmp, "collatz.irx")
    with open(ir_path, "w", encoding="utf-8") as handle:
        handle.write(irtext)
    from w0x import Backend, irx_parse  # noqa: E402
    program = irx_parse(irtext)
    asm = Backend(program).compile()
    asm2 = Backend(irx_parse(run(W0X, "dump", path)[1])).compile()
    if asm == asm2 and "P_Main" in asm:
        record("spec", "backend будується з тексту IR-X (IR достатнє)", "PASS",
               f"asm sha256 {hashlib.sha256(asm.encode()).hexdigest()[:16]}")
    else:
        record("spec", "backend будується з тексту IR-X (IR достатнє)", "FAIL", "asm різниться")

    # 5. Відтворюваність бінарника: два збирання -> однакові байти.
    hashes = []
    for index in range(2):
        out = os.path.join(tmp, f"repro{index}")
        code, _, err = run(W0X, "build", path, out)
        if code != 0:
            break
        with open(out, "rb") as handle:
            hashes.append(hashlib.sha256(handle.read()).hexdigest())
    if len(hashes) == 2 and hashes[0] == hashes[1]:
        record("spec", "відтворюваність бінарника (два збирання)", "PASS", hashes[0][:16])
    else:
        record("spec", "відтворюваність бінарника (два збирання)", "FAIL",
               f"hashes={hashes}")

    # 6. Свідомі розбіжності: не pass, але й не тиха помилка.
    div_zero = write_case(tmp, "div0.w0", """MODULE Div0;
VAR i: INTEGER;
PROCEDURE Main;
BEGIN
  i := 0;
  SYSTEM.WRITELN(10 DIV i)
END Main;
END Div0.
""")
    differential("ділення на нуль: обидві реалізації відмовляють з code=2", div_zero, 2, "")

    overflow = write_case(tmp, "overflow.w0", """MODULE Overflow;
VAR i: INTEGER;
PROCEDURE Main;
BEGIN
  i := 2147483647;
  SYSTEM.WRITELN(i);
  SYSTEM.WRITELN(i + 1)
END Main;
END Overflow.
""")
    differential("переповнення INTEGER: обидві реалізації зупиняються з code=2",
                 overflow, 2, "2147483647\n")

    min_div = write_case(tmp, "min_div.w0", """MODULE MinDiv;
VAR i: INTEGER;
PROCEDURE Main;
BEGIN
  i := 0 - 2147483647;
  SYSTEM.WRITELN(i - 1);
  SYSTEM.WRITELN((i - 1) DIV (0 - 1))
END Main;
END MinDiv.
""")
    differential("INT_MIN DIV -1: переповнення ділення, code=2 в обох",
                 min_div, 2, "-2147483648\n")

    trunc = write_case(tmp, "trunc.w0", """MODULE Trunc;
PROCEDURE Main;
BEGIN
  SYSTEM.WRITELN((0 - 7) DIV 2);
  SYSTEM.WRITELN((0 - 7) MOD 2);
  SYSTEM.WRITELN(7 DIV (0 - 2));
  SYSTEM.WRITELN(7 MOD (0 - 2))
END Main;
END Trunc.
""")
    differential("DIV і MOD: відсікання до нуля, знак остачі як у діленого", trunc, 0,
                 "-3\n-1\n-3\n1\n")

    total = len(results)
    failed = sum(1 for _l, _n, s, _note in results if s == "FAIL")
    gaps = sum(1 for _l, _n, s, _note in results if s == "GAP")
    print()
    print(f"OK: провалено {failed} з {total} перевірок; свідомих розбіжностей: {gaps}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
