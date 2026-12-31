# Перевірки

[English version](README.md)

У цій теці зібрано матеріали для перевірки мови Anu.

Windows x86-64 — основна платформа розробки й обов'язкових CI-перевірок. Звичайний
набір запускай у PowerShell командою `cargo test --locked`; він перевіряє нативну
генерацію та виконання PE self-hosted компілятором Anu. Окремий Linux workflow
запускає корпус доказів Rattle і Linux differential harness; див.
[Linux workflow](../.github/workflows/linux-check.yml) та
[посібник розробки на Windows](../docs/WINDOWS-DEVELOPMENT.uk.md).

Для `check`, `build` і `run` замість шляху до файла можна передати `-`, щоб прочитати код
зі stdin. `run -` споживає stdin як вихідний код, тому запущена програма отримає
кінець stdin. Інтеграційні тести перевіряють `check -`, `build -` і `run -` у Windows
та Linux.

- `anu.rs` — стандартний інтеграційний тест Cargo мовою Rust. Portable-тести перевіряють `check`, `build` і `run`, зокрема повторне читання через `system::read_some` до EOF (600 001 байт у буфері 1 024 байти), stdin, аргументи процесу, точну раціональну арифметику й зростання чисел, ділення на нуль та цілочислову арифметику зі степенями двійки. Windows x86-64 також перевіряє нативний PE та сім побайтово однакових self-hosted PE-поколінь після Rust-bootstrap; сьоме покоління компілює й запускає контроль потоку, масиви, AVX2-заповнення, AVX2-копіювання та дроби. Linux x86-64 додатково перевіряє рекурсію й дроби з `RLIMIT`-лімітами та Linux seed-bootstrap. Ці Linux-специфічні ресурсні контракти не заявлені для Windows.
- Windows backend використовує Win32 API для консолі, heap, розбору командного рядка й перетворення UTF-16 на UTF-8.
- `rattle_comparison.rs` — Linux x86-64 differential harness. Він порівнює спільні приклади й обмежені arithmetic, evaluator та grammar-mutation випадки між seed-компілятором Anu, self-hosted поколіннями, `rustc` і pinned Rattle. Rattle запускається з `--unproved`; це поведінкове порівняння, не формальний доказ.
- `core/` — приклади підтримуваного ядра, випадки помилок, приклади заборонених конструкцій і `09-checker.anu` — написаний на Anu checker задокументованої граматики ядра.
- Linux comparison друкує PASS для кожного fixture після звірки статусу, stdout і stderr між Anu, `rustc` та Rattle. Запускай `cargo test -- --nocapture` у налаштованому Linux-середовищі, щоб побачити звіти; CI теж використовує цей параметр.
- `cargo test` перевіряє кожен верхньорівневий fixture `core/*.anu` і `core/errors/*.anu` за явними очікуваннями прийняття у `anu.rs`, зокрема з урахуванням відомих меж часткової перевірки типів. Усі fixtures з `core/forbidden/` мають відхилятися з діагностикою номера рядка й байтового стовпця. Виявлені невідповідності типів також показують очікуваний і фактичний тип; для інших помилок типів повідомлення може бути менш точним. Оновлюй очікування під час додавання fixture або розширення підтримки компілятора; ця матриця фіксує поточну поведінку, а не доводить усю поведінку мови.
- Виведи матрицю можливостей компілятора для кожного fixture командою `cargo test --test anu capability_matrix -- --nocapture --test-threads=1`. Вона показує приклади, які приймаються й відхиляються, та підсумки для підтримуваного ядра, часткового type checker-а й заборонених конструкцій. У звіті розрізняються Windows PE backend і self-hosted компілятор Linux x86-64; інші платформи запуску не заявлені як підтримувані.
- `rattle/` — спільні вихідні fixtures для Linux differential harness. Він порівнює статус, stdout і stderr між Anu CLI, seed-компілятором, self-hosted поколіннями, `rustc` і Rattle та перевіряє згенеровані arithmetic, evaluator і grammar-mutation випадки. Це обмежений regression corpus, не необмежений fuzzing і не oracle всієї мови.
- `benches/compiler_comparison.rs` — окремий бенчмарк для Linux x86-64, який не входить до `cargo test`. Він вимірює затримку компіляції, час запуску виконуваних файлів і їхній розмір для спільних прикладів; див. [бенчмарки компіляторів](../docs/COMPILER-BENCHMARKS.uk.md).
- `semantics/` — виконувані приклади поведінки мови, описаної в [українському описі мови](../docs/reference/language.uk.md).
- `rattle_comparison.rs` запускається лише на Linux x86-64 і входить до workflow `Linux check`. Його Rattle-запуски використовують `--unproved`, тому порівняння виводу не є формальними доказами.
- `gpu_backend.rs` перевіряє ізольоване PTX-ядро sm_61 XOR проти скалярного CPU-результату, примусову відмову GPU з безпечним fallback і, за наявності сумісного CUDA-пристрою, реальний driver-запуск. Цей backend не є частиною семантики Anu й не виконує автоматичного перенесення програм на GPU.
- `architecture/` — дозволені, заборонені й не класифіковані приклади залежностей модулів для перевірника репозиторію з опису [контрактів залежностей модулів](../docs/ARCHITECTURE-CONTRACTS.uk.md). Запусти `bash scripts/test-module-boundaries.sh`; перевірник розпізнає лише описані форми імпорту й оголошень та не гарантує поведінку компілятора.
- `verification/` — корпус контрактів для формальної перевірки Rattle та Linux/Bazel proof runner. Workflow `Linux check` запускає контрактні докази Rattle й Anu proof examples; їхні результати треба відокремлювати від behavioral comparison harness. Свідок демонструє один конкретний виклик із передумовами, але не доводить компілятор чи всю поведінку програми.

Запускай інтеграційні тести Anu у Windows командою `cargo test --locked`. Для Rattle
використовуй Linux workflow `Linux check`: job `proofs` виконує формальні proof scripts,
а job `compare` запускає Linux ELF harness із закріпленим компілятором. У порівняльному
harness Rattle працює з `--unproved`; це лише перевірка поведінки, не заміна proof job.
