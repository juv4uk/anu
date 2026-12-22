# x86_64 freestanding backend — first slice

`src/x86_freestanding.rs` is a deterministic GNU assembly consumer of the
shared admitted `Ir`. It imports its numeric value representation from the
`wsm-os-target` crate pinned in `Cargo.toml`; it does not copy Rust
`my_lisp::Value`, NaN-boxing, or host pointer layouts.

The initial supported surface is intentionally bounded:

- integer, `()` and `t` immediates;
- quoted integers, symbols, proper lists and dotted lists;
- quoted strings are rejected (the target ABI has no distinct string value);
- `cons`, `car`, `cdr`, `eq` and `atom` through the versioned `wsm_*` ABI;
- `cond` boolean branching (checking strict `()` identity);
- checked fixnum arithmetic (`+`, `-`) yielding opaque boundary errors on overflow;
- loop-optimized self-tail-calls (constant stack frame footprint).

Every other IR node fails during a complete preflight pass before the output
buffer exists. There is no libc, syscall, filesystem, C-backend fallback, or
claim of full my-lisp 3.0 support.

## SENS source CLI path

`cml repl-x86-asm <source.lisp> <compiler-export.lisp|-> <sens-bin> <sens-trit-bin>`
accepts a source file, a compiler export (or `-` to read the export from stdin),
and the `sens` and `sens-trit` executables. It asks SENS to mint a temporary
T5M `.sens` file, obtains its binary view with `sens-trit view`, lowers that
view using the supplied export, and prints x86 assembly to stdout. The temporary
directory is removed when the command exits; this command emits assembly but
does not execute it. The main CI smoke test checks a small source fixture,
expected assembly fragments, and success/failure exit codes.

## Current self-hosting boundary

Current SENS lowering preserves exact `DomainIdentity` values as typed data in
`Ir` and `Quoted`; only SENS-verified `DomainCall` nodes represent executable
language mechanisms. The x86 backend rejects these identity values before
emitting assembly because the pinned `wsm-os-target` ABI has no admitted,
width-preserving representation for them. Exact D1 predicates use the separate
`Ir::PredicateBit` node and pinned `wsm_predicate_bit_0/1` singleton imports;
this does not coerce host truthiness. The full compiler nucleus can now reach
CML IR, but it does not yet produce an executable x86 image; that next step
needs an explicit target-runtime representation, not a payload/width guess.

The emitted entry point follows the target contract:

```text
Value wsm_entry(RuntimeContext *context)
```

It preserves the opaque context in callee-saved `r12`, keeps the stack aligned
before runtime calls, preserves the SysV AMD64 callee-saved register, disables
the executable stack note, and returns the final value word in `rax`.

`tests/x86_freestanding_test.rs` assembles generated `.s` with a real host
assembler and inspects the resulting object with `nm -u`. Undefined symbols
must be a subset of the target contract's `wsm_*` runtime imports. Runtime
behavior and QEMU boot parity remain separate later milestones.

---

# x86_64 freestanding backend — перший зріз (Ukrainian)

`src/x86_freestanding.rs` є детермінованим генератором GNU assembly з
узгодженого (admitted) `Ir`. Він імпортує своє числове представлення значень
через крейт `wsm-os-target`, закріплений (pinned) у `Cargo.toml`; він не копіює
Rust `my_lisp::Value`, NaN-boxing, чи макети вказівників хоста.

Початкова підтримувана поверхня навмисно обмежена:

- integer, `()` та `t` літерали (immediates);
- quoted integers, символи, звичайні (proper) та точкові (dotted) списки;
- quoted strings відхиляються: цільовий ABI ще не має окремого string value;
- `cons`, `car`, `cdr`, `eq` та `atom` через версіонований ABI `wsm_*`;
- логічні розгалуження `cond` (перевірка строгої ідентичності `()`);
- безпечна (checked) fixnum арифметика (`+`, `-`), яка при переповненні
  повертає помилку виходу за межі;
- само-рекурсивні хвостові виклики, оптимізовані в цикли (сталий розмір фрейму стеку).

Будь-який інший IR-вузол зазнає невдачі (fails) під час повного етапу
попередньої перевірки (preflight) ще до створення вихідного буфера. Тут
немає libc, системних викликів (syscalls), файлової системи, fallbacks на
C-backend, чи претензій на повну підтримку `my-lisp 3.0`.

## CLI-шлях від джерела SENS

Команда `cml repl-x86-asm <source.lisp> <compiler-export.lisp|-> <sens-bin> <sens-trit-bin>`
приймає файл джерела, compiler export (або `-`, щоб прочитати export зі stdin),
а також виконувані файли `sens` і `sens-trit`. Вона просить SENS створити
тимчасовий T5M-файл `.sens`, отримує його двійкову проєкцію через `sens-trit view`,
знижує її з наданим export і друкує x86 assembly у stdout. Тимчасовий каталог
видаляється після завершення; команда генерує assembly, але не виконує його.
Smoke-тест основного CI перевіряє малий source fixture, очікувані фрагменти
assembly та коди завершення для успішного й некоректного викликів.

## Поточна межа самокомпіляції

Поточне зниження SENS зберігає exact `DomainIdentity` як типізовані дані в
`Ir` і `Quoted`; лише перевірені SENS вузли `DomainCall` представляють
виконувані мовні механізми. x86 backend відхиляє ці identity до генерації
assembly, бо pinned ABI `wsm-os-target` ще не має допущеного представлення зі
збереженням ширини. Exact D1 predicate має окремий вузол `Ir::PredicateBit` і
використовує pinned singleton imports `wsm_predicate_bit_0/1`, без host
truthiness. Повне ядро компілятора доходить до CML IR, але ще не утворює
виконуваний x86-образ; наступний крок потребує явного представлення в target
runtime, а не здогадки за payload чи шириною.

Згенерована точка входу відповідає цільовому контракту:

```text
Value wsm_entry(RuntimeContext *context)
```

Він зберігає непрозорий (opaque) контекст у callee-saved регістрі `r12`,
підтримує вирівнювання стеку перед викликами runtime, зберігає callee-saved
регістри згідно із SysV AMD64, вимикає прапорець виконуваного стеку (executable
stack note) і повертає кінцеве значення у регістрі `rax`.

`tests/x86_freestanding_test.rs` асемблює згенерований `.s` за допомогою
реального асемблера хоста та інспектує отриманий об'єкт через `nm -u`. 
Невизначені (undefined) символи повинні бути лише підмножиною імпортів
`wsm_*` з цільового контракту. Перевірка поведінки під час виконання та
завантаження в QEMU (QEMU boot parity) є окремими, пізнішими віхами.

FS boundary: hosted WSM filesystem names such as `"notes/today"` remain
strings and are not silently re-encoded as image-local symbols by this
backend. A future freestanding FS image needs a separately ratified string
or name-reference representation.

Межа FS: імена hosted WSM filesystem, наприклад `"notes/today"`, залишаються
рядками й не перекодовуються мовчки в image-local symbols. Майбутній
freestanding FS image потребує окремо ратифікованого представлення рядка або
посилання на ім'я.
