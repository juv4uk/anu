<!-- vyshnia-logo -->
<h5 align="center"><samp>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;,-.&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;,'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.--'.-'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;.&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;'&nbsp;.&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;`---'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;.-~~~~~~~~~~~~~~~~~~~~~-.<br>
&nbsp;(&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;)<br>
&nbsp;`-.__.-~~-.__.-~~-.__.--'<br>
&nbsp;|&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;|<br>
&nbsp;|=======================|<br>
&nbsp;|&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;|<br>
&nbsp;|_______________________|
</samp></h5>

# cml

**Автор · Author:** [AHAPXICT](https://github.com/juv4uk)

**Виправлення історичної атрибуції інструментів:** [заява власника](docs/AUTHORSHIP-ATTRIBUTION-CORRECTION-2026-12-23.md).

**Heterogeneous AOT compiler middle-end for SENS (historically my-lisp)**

[Українська](#українська) · [English](#english) · [Deutsch](#deutsch) · [Документація / CURRENT.md](docs/CURRENT.md) · [Архів](docs/archive/README.md)

## Українська

`cml` — це heterogeneous middle-end і Ahead-of-Time (AOT) компілятор для SENS (історична назва напряму — `my-lisp`). Він знижує єдиний semantic IR до CPU/C, GPU compute backends, виконання `fpga-lisp`, вузького freestanding x86_64 assembly target для `wsm-os` та експериментальної WASI Preview 1 цілі, залишаючи можливості backend'ів явними й fail-closed.

Семантична влада належить SENS: CML споживає точні доменно-кваліфіковані ідентичності, закони, докази та статуси, а власні AST/IR, lowering і backend-механізми залишаються відповідальністю CML. CML ще не заявляє повну production-сумісність з Contract 12.0; поточний supported pin і спостережувана upstream authority відстежуються окремо в [`docs/CURRENT.md`](docs/CURRENT.md) та [`compatibility.lisp`](compatibility.lisp).

Цей підхід відділяє семантику мови від фізичного виконання. Поточний graph має live CPU, CUDA і FPGA шляхи, включно з host-staged typed-buffer→FPGA-register edge; прямий GPU→FPGA transfer не заявляється.

### Дослідження: мале ядро (стан на 24.12.2026)

Окремо від компілятора `cml` у [`research/rattle/`](research/rattle/CORE.md) росте мала мова для агентів: підмножина Rust за принципами Вірта ([ADR-007](docs/decisions/2026-12-23-rattle-core-subset.md)). Вона не змінює ні семантику SENS, ні IR чи backend `cml`.

- Основний компілятор - `rustc`, другий - Rattle (чужа мова, Apache-2.0); обидва перевіряються в [CI](.github/workflows/rattle-core.yml).
- Мова сама розповідає про себе: `python research/rattle/core.py --opys`; типові помилки компілятора дають пораду, як написати правильно.
- Два перевірники (еталон і написаний самим ядром) та випадкове порівняння з обчисленням у Python. Це перевірки, а не доведення.
- Rattle [доводить](research/rattle/dokazy/README.md) вимоги й обіцянки малих процедур, записані звичайним `assert!`.
- Дві задачі із SENS дали той самий результат, що й оригінали: [розстановки D3](research/rattle/sens-d3/README.md) і [розставляч функцій](research/rattle/sens-rozstavliach/README.md). Вони нічого не ратифікують.

Компілятор підтримує:
- Змінні (через ін'єкцію пошуку в середовищі на етапі компіляції)
- `cond` (логіка розгалуження, скомпільована в `JF`/`RET`)
- `lambda` (замикання, які самостійно прив'язують аргументи до середовища)
- `let`, знижений до негайно викликаної `lambda` без нової FPGA-примітиви
- Стандартні примітиви (`cons`, `car`, `cdr`, `eq`, `atom`)
- Явні форми quote (`(quote ...)`)
- Стек викликів (програмний стек `R11` для збереження середовища та адреси повернення)

### Виміряно

| Завдання | Запуск скомпільованого | Запуск інтерпретатором |
|---|---:|---:|
| `count-down 5000` | 6,9 мс | 116,8 мс |
| `length`/`map` над списком із 10 | 1,9 мс | 25,6 мс |

Один прогін на одній машині, разом із запуском самого процесу; компіляція окремо коштує 0,7–0,9 с, тож виграш — там, де програму запускають багато разів. [Метод і межі](docs/CML-PERFORMANCE-BENCHMARKS-2026-09-10.md).

Цей компілятор разом з усією історією влито також до [SENS, тека `compiler/`](https://github.com/juv4uk/sens/tree/main/compiler) (22 грудня 2026).

### Перевірювані напрями виконання

| Напрям | Що реалізовано | Де перевіряти |
|---|---|---|
| C / CPU | C backend і CPU compute-шлях | [C backend tests](tests/c_backend_test.rs), [C conformance](tests/c_backend_conformance_test.rs), [CPU compute](tests/cpu_compute_backend_test.rs) |
| CUDA | Runtime та обчислювальний шлях для GPU; живі перевірки залежать від доступного CUDA-пристрою | [CUDA runtime](docs/cuda-runtime.md), [CUDA tests](tests/gpu_cuda_test.rs), [CUDA live tests](tests/gpu_cuda_live_test.rs), [execution-graph live tests](tests/execution_graph_cuda_live_test.rs) |
| FPGA | CML → assembler → Icarus Verilog simulation та перевірка результату; це не доказ запуску CML-програми на фізичній платі | [Testing protocol](docs/testing.md), [conformance test](tests/conformance_test.rs), [FPGA execution graph](tests/execution_graph_fpga_test.rs) |
| Freestanding x86_64 | Обмежена freestanding-ціль; підтриману мовну підмножину й обмеження наведено в документації | [x86 backend](docs/x86-freestanding-backend.md), [x86 tests](tests/x86_freestanding_test.rs) |
| WASI Preview 1 | Експериментальна ціль на основі наявного C runtime, не повна підтримка поточного SENS Contract 12.0 | [WASI backend](docs/wasi-backend.md), [WASI tests](tests/wasi_backend_test.rs) |

Посилання ведуть на реалізації, протоколи й тестові точки входу; вони не є заявою, що кожен апаратно-залежний або спеціалізований CI-прогін пройшов на поточному commit. Наведена вище таблиця швидкодії стосується лише двох CPU workloads і не є бенчмарком CUDA чи FPGA.

### Поточні обмеження
- Generic calls зв'язують щонайбільше 8 аргументів; зайві аргументи ще не відхиляються явно.
- Conformance runner канонічно декодує atoms, fixnums, proper lists і dotted lists із FPGA heap; непідтримувані мовні форми досі пропускаються явно.
- Tier-1 error fixtures теж спостережувані: компілятор класифікує статичні помилки арності/невідомого символу, а FPGA повертає runtime-помилки типу через машинозчитуваний канал результату.
- Сирцеві strings знижуються до `Ir::String` (окремий IR-варіант); fpga-lisp ще не має окремого runtime string tag.
- Inexact numbers і точні rationals не підтримуються цільовим представленням.

### Стан фіксації Target ABI

Freestanding x86_64 backend залежить від `wsm-os-target`, зафіксованого на
нейтральному репозиторії
[`wsm-target-contract`](https://github.com/juv4uk/wsm-target-contract). CML і
`wsm-os-lisp` є рівноправними споживачами цього ABI: CML емітує код за його
правилами, а `wsm-os-lisp` надає рантайм і платформові докази. Це прибирає
старий циклічний зв'язок репозиторіїв і не є заявою, що поточний рантайм чи
boot-шлях `wsm-os` уже покритий.

[`compatibility.lisp`](compatibility.lisp) фіксує підтриману версію SENS language contract, ISA contract fpga-lisp, перевірені SHA, підтриману поверхню й відомі прогалини цієї ревізії компілятора.

Freestanding x86_64 зріз окремо описаний у
[`docs/x86-freestanding-backend.md`](docs/x86-freestanding-backend.md). Наразі
він підтримує literals, явний `(quote ...)`, `cons`/`car`/`cdr`/`eq`/`atom`, `cond`, арифметику з перевіркою (`+`/`-`), та loop-optimized self-tail-calls, без заяви про повну
мовну або boot parity.

Експериментальний WASI Preview 1 backend описано в
[`docs/wasi-backend.md`](docs/wasi-backend.md). Це окрема ціль на основі
наявного C runtime, а не оновлення x86-64 ABI чи заява про повну підтримку
поточного SENS Contract 12.0.

[Переглянути результати тестів](test_results.md) · [Тестування](docs/testing.md)

### Пов'язані репозиторії екосистеми SENS
- [SENS](https://github.com/juv4uk/sens): Мова та єдине джерело семантичної влади.
- [cml](https://github.com/juv4uk/cml): Цей гетерогенний middle-end компілятор.
- [fpga-lisp](https://github.com/juv4uk/fpga-lisp): Апаратна Lisp-машина та асемблер.
*(Примітка: фундаментальні проєкти на кшталт `wsm` (`() -> математика`) є окремими незалежними напрямами дослідження і не є споживачами CML IR).*

### Збірка та Запуск

```bash
cargo build
cargo run -- path/to/source.lisp
cargo run -- wasi path/to/source.lisp out.wasm
```
Потрібен stable Rust **1.88 або новіший**; це мінімум, оголошений у `Cargo.toml` і перевірюваний основним CI.
Для WASI потрібен Clang із sysroot `wasm32-wasip1`; запуск перевіряється через
сумісний WASI runtime.

## English

`cml` is an Ahead-of-Time (AOT) compiler middle-end for SENS (historically named `my-lisp`). It lowers one semantic IR toward CPU/C, GPU compute backends, `fpga-lisp` execution, a bounded freestanding x86_64 assembly target for `wsm-os`, and an experimental WASI Preview 1 target. Backend capabilities remain explicit and fail-closed.

Semantic authority belongs to SENS: CML consumes exact domain-qualified identities, laws, proofs, and statuses, while CML owns its AST/IR, lowering, and backend mechanisms. CML does not yet claim full production compatibility with Contract 12.0; the supported pin and observed upstream authority are tracked separately in [`docs/CURRENT.md`](docs/CURRENT.md) and [`compatibility.lisp`](compatibility.lisp).

This approach separates language semantics from physical execution. The current graph has live CPU, CUDA, and FPGA paths, including a host-staged typed-buffer-to-FPGA-register edge; direct GPU-to-FPGA transfer is not claimed.

The compiler handles:
- Variables (via compile-time environment lookup injection)
- `cond` (branching logic compiled to `JF`/`RET`)
- `lambda` (closures that self-bind arguments to an environment)
- `let` lowered as an immediately invoked `lambda`, without a new FPGA primitive
- Standard primitives (`cons`, `car`, `cdr`, `eq`, `atom`)
- Explicit quote forms (`(quote ...)`)
- Call Stack (`R11` software stack for environment and link preservation)

### Current Limitations
- Generic calls bind at most 8 arguments; additional arguments are not yet rejected explicitly.
- The conformance runner canonically decodes atoms, fixnums, proper lists, and dotted lists from the FPGA heap; unsupported language forms are still skipped explicitly.
- Tier-1 error fixtures are observable too: the compiler classifies static arity/unknown-symbol failures, while FPGA execution reports runtime type failures through a machine-readable result channel.
- Source strings lower to `Ir::String` (separate IR variant); fpga-lisp still has no distinct runtime string tag.
- Inexact numbers and exact rationals are not supported by the target representation.

### Target ABI Pinning Status
The x86_64 freestanding backend depends on `wsm-os-target`, pinned to the
neutral [`wsm-target-contract`](https://github.com/juv4uk/wsm-target-contract)
repository. CML and `wsm-os-lisp` are equal consumers of this target ABI:
CML emits code against it; `wsm-os-lisp` supplies its runtime and platform
evidence. This replaces the legacy repository cycle and does not claim that
the current `wsm-os` runtime or boot path is already covered.

[`compatibility.lisp`](compatibility.lisp) records the supported SENS language-contract version, fpga-lisp ISA contract, tested SHAs, supported surface, and known gaps for this compiler revision.

The freestanding x86_64 slice is documented separately in
[`docs/x86-freestanding-backend.md`](docs/x86-freestanding-backend.md). It
currently supports literals, explicit `(quote ...)`, `cons`/`car`/`cdr`/`eq`/`atom`, `cond`, checked fixnum arithmetic (`+`/`-`), and loop-optimized self-tail-calls;
this is not a claim of full language or boot parity.

The experimental WASI Preview 1 target is documented in
[`docs/wasi-backend.md`](docs/wasi-backend.md). It is a separate adapter over
the existing C runtime, does not change the x86-64 ABI, and does not claim full
support for current SENS Contract 12.0 source semantics.

[View Test Results](test_results.md) · [Testing](docs/testing.md)

### Related Repositories (SENS ecosystem)
- [SENS](https://github.com/juv4uk/sens): The language and sole source of semantic authority.
- [cml](https://github.com/juv4uk/cml): This heterogeneous compiler middle-end.
- [fpga-lisp](https://github.com/juv4uk/fpga-lisp): The hardware Lisp machine and assembler.
*(Note: independent foundational research projects like `wsm` (`() -> mathematics`) are separate research tracks and do not consume CML IR).*

### Build and Run

```bash
cargo build
cargo run -- path/to/source.lisp
cargo run -- wasi path/to/source.lisp out.wasm
```
CML requires stable Rust **1.88 or newer**; this minimum is declared in `Cargo.toml` and exercised by the main CI workflow.
WASI requires Clang with a `wasm32-wasip1` sysroot; run the module with a
compatible WASI runtime.

## Deutsch

`cml` ist ein heterogenes AOT-Compiler-Middle-End für SENS (historisch `my-lisp` genannt). Es senkt eine gemeinsame semantische IR zu CPU/C-, GPU-Compute-Backends, `fpga-lisp` sowie experimentellen WASI- und freistehenden x86_64-Zielen ab; Backend-Fähigkeiten bleiben explizit und fail-closed.

Dieser Ansatz trennt Sprachsemantik von physischer Ausführung. Der aktuelle Graph hat live CPU-, CUDA- und FPGA-Pfade einschließlich eines host-gestagten Typed-Buffer→FPGA-Register-Pfads; direkter GPU→FPGA-Transfer wird nicht behauptet.

Der Compiler verarbeitet:
- Variablen (über beim Kompilieren injiziertes Umgebungs-Lookup)
- `cond` (Verzweigungslogik, kompiliert zu `JF`/`RET`)
- `lambda` (Closures, die ihre Argumente selbst an eine Umgebung binden)
- `let`, abgesenkt zu einer sofort aufgerufenen `lambda` ohne neue FPGA-Primitive
- Standardprimitiven (`cons`, `car`, `cdr`, `eq`, `atom`)
- Explizite Quote-Formen (`(quote ...)`)
- Aufrufstapel (`R11` Software-Stack für Umgebungs- und Rücksprungadressenspeicherung)

### Aktuelle Einschränkungen
- Generische Aufrufe binden höchstens 8 Argumente; zusätzliche Argumente werden noch nicht explizit abgelehnt.
- Der Konformitätsrunner dekodiert Atome, Fixnums, echte Listen und Dotted Lists aus dem FPGA-Heap kanonisch; nicht unterstützte Sprachformen werden weiterhin explizit übersprungen.
- Auch Tier-1-Fehler-Fixtures sind beobachtbar: Der Compiler klassifiziert statische Stelligkeits- und Unbekanntes-Symbol-Fehler, während das FPGA Laufzeit-Typfehler über einen maschinenlesbaren Ergebniskanal meldet.
- Quell-Strings werden zu `Ir::String` (separater IR-Variant) abgesenkt; fpga-lisp besitzt noch kein eigenes Laufzeit-String-Tag.
- Inexakte Zahlen und exakte rationale Zahlen werden von der Zieldarstellung nicht unterstützt.

[`compatibility.lisp`](compatibility.lisp) hält die unterstützte SENS-Sprachvertragsversion, den fpga-lisp-ISA-Vertrag, geprüfte SHAs, die unterstützte Oberfläche und bekannte Lücken dieser Compilerrevision fest.

Das experimentelle WASI-Preview-1-Ziel ist in
[`docs/wasi-backend.md`](docs/wasi-backend.md) beschrieben; es ändert weder
die x86-64-ABI noch behauptet es vollständige Unterstützung des aktuellen
SENS-Contract-12.0-Quellsemantik.

Der freistehende x86_64-Slice ist separat dokumentiert in
[`docs/x86-freestanding-backend.md`](docs/x86-freestanding-backend.md). Er
unterstützt derzeit Literale, explizites `(quote ...)`, `cons`/`car`/`cdr`/`eq`/`atom`, `cond`, überprüfte Fixnum-Arithmetik (`+`/`-`) und loop-optimierte Self-Tail-Calls;
dies ist kein Anspruch auf vollständige Sprach-oder Boot-Parität.

[Testergebnisse anzeigen](test_results.md) · [Testen](docs/testing.md)

### Verwandte Repositories
- [fpga-lisp](https://github.com/juv4uk/fpga-lisp): Die Hardwarearchitektur und Assembler.
- [SENS](https://github.com/juv4uk/sens): Die Sprache und einzige semantische Autorität.
- [cml](https://github.com/juv4uk/cml): Dieser Compiler.

### Erstellen und Ausführen

```bash
cargo build
cargo run -- path/to/source.lisp
```
CML benötigt stable Rust **1.88 oder neuer**; diese Mindestversion ist in `Cargo.toml` festgelegt und wird im Haupt-CI geprüft.

## Ліцензія та походження

**Авторство.** Авторська робота в цьому репозиторії є виключно роботою AHAPXICT. Автор не дозволяє применшувати його внесок у розвиток наук і технологій або приписувати його роботу машині чи іншій людині.

**Authorship.** The authored work in this repository is solely the work of AHAPXICT. The author does not permit belittling this contribution to science and technology, or attributing the work to a machine or to another person.

**Машини не є суб'єктами авторства.** AI-модель, агент або програмний інструмент не має суб'єктності й не може бути автором чи співавтором. Його назва в історичному Git trailer `Co-authored-by` не створює авторства, частки авторства або прав на твір. Авторська робота власника — робота AHAPXICT; інструменти є лише засобами її створення.

Оригінальні авторські матеріали CML поширюються під [ВОЛЬНОСТЯМИ](LICENSE). Це не змінює ліцензій Cargo-залежностей, upstream-коду, форків, vendored-компонентів чи інших сторонніх матеріалів: кожен зберігає власні copyright, LICENSE, SPDX та NOTICE. Точний перелік і scope зафіксовано в [THIRD-PARTY-NOTICES.md](docs/THIRD-PARTY-NOTICES.md).

ВОЛЬНОСТІ — короткий людяний текст про свободу користування, вивчення, зміни й творення нового, взаємність волі, свободу наступників і прагнення зменшувати залежність. Їхні переваги — зрозумілість, стислість, етична послідовність і відсутність надмірної бюрократичної мови. Усе сказано в самому LICENSE; не домислюйте того, чого в ньому немає.

Повна [політика ВОЛЬНОСТЕЙ](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md) обов'язкова для агентів і всіх змін. Наша авторська робота — ВОЛЬНОСТІ; чужі матеріали — під їхніми власними умовами.

Cargo dependencies `wgpu`, `pollster`, `cudarc` та інші залежності зберігають задекларовані MIT OR Apache-2.0 або інші upstream-умови; див. [THIRD-PARTY-NOTICES.md](docs/THIRD-PARTY-NOTICES.md).

Власник відкликав машинну атрибуцію, зафіксовану в історичних трейлерах. Самі старі повідомлення комітів поки не переписані; підтверджені записи наведено в [заяві власника для цього репозиторію](docs/AUTHORSHIP-ATTRIBUTION-CORRECTION-2026-12-23.md) та [центральному реєстрі](https://github.com/juv4uk/pravda/blob/master/docs/AUTHORSHIP-CORRECTIONS-2026-12-23.md).
