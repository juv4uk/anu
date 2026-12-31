# Розробка Anu на Windows

[English version](WINDOWS-DEVELOPMENT.md)

Windows x86-64 — основна локальна платформа розробки й запуску Anu. Використовуй PowerShell і нативний Cargo CLI; звичайний цикл збірки, тестування та запуску програм виконується безпосередньо у Windows.

## Потрібні інструменти

- Windows x86-64.
- Git for Windows.
- Rustup і Cargo. `rust-toolchain.toml` у репозиторії вибирає потрібний проєкту toolchain під час запуску команди з кореня репозиторію.
- Visual Studio Build Tools або Visual Studio з робочим навантаженням розробки C++ і Windows SDK — для MSVC linker та бібліотек Windows.
- PowerShell.

## Зібрати й запустити

У PowerShell із кореня репозиторію:

```powershell
rustc --version
cargo --version
cargo build --release --locked
cargo run -- help
cargo run -- check tests\core\03-control.anu
cargo run -- run tests\core\03-control.anu
```

Приклад виведе `120 5`. Щоб створити й запустити нативний виконуваний файл Windows:

```powershell
cargo run -- build tests\core\03-control.anu target\windows-smoke.exe
& .\target\windows-smoke.exe
```

Windows backend створює PE32+, а `anu run` запускає цей файл безпосередньо. Rust host і Cargo залишаються частиною toolchain Windows; у цій збірці вихідний код компілятора Anu вибирає Windows-ціль генерації коду.

## Додати локальний компілятор до `PATH`

У PowerShell із кореня репозиторію підключи помічник до поточної сесії:

```powershell
. .\scripts\use-anu.ps1
anu help
```

Помічник надає перевагу локальній Cargo-збірці в `target\release` або `target\debug`, а потім шукає розпакований Windows-реліз. Якщо в репозиторії є лише Windows ZIP у `target\release-v*`, помічник за наявності перевіряє його за сусіднім `SHA256SUMS` і розпаковує в `target\agent-tools\anu`. Він задає `ANU_BIN` для вибраного виконуваного файла й змінює `PATH` лише поточного процесу PowerShell, не зберігаючи глобальні зміни. Якщо бінарника немає, виконай `cargo build --release --locked` і знову підключи помічник.

## Перевірити зміни

Звичайні команди перевірки на Windows:

```powershell
cargo fmt --all -- --check
cargo clippy --locked --test anu -- -D warnings
cargo test --locked -- --nocapture
```

Windows suite перевіряє нативний PE backend Anu та self-hosted покоління; Rattle тут не запускається. Workflow `Linux check` запускає Linux differential harness та окремий proof job Rattle. Порівняльний harness використовує `--unproved` і перевіряє лише вибрану поведінку; формальні результати дає proof job. Точні шляхи Linux CI описано в [посібнику з тестів](../tests/README.uk.md).

Тести Windows також перевіряють заголовок і нативне виконання PE, точну раціональну арифметику, консольний ввід/вивід Windows і доступ до аргументів командного рядка. Окремий self-hosting тест перевіряє сім поколінь та їхні smoke-програми з керуванням потоком, масивами, AVX2-заповненням, AVX2-копіюванням і дробами.

## Обслуговування Linux-цілі

Форматування, Clippy, Anu-тести й Windows self-hosting запускаються на Windows. Linux залишається ціллю релізу: релізний workflow збирає та smoke-тестує ELF, а `Linux check` окремо запускає Rattle-докази й differential harness. Окремий ручний workflow оновлює Linux seed, бо це ELF-виконуваний файл.

- Workflow `Linux check` запускає формальні контракти Rattle та Linux ELF differential harness.
- Differential harness запускає Rattle з `--unproved`: це runtime-порівняння, а не доведення теорем.
- Linux-only resource-limit fixtures залишаються в тестовому коді, але не запускаються обов'язковим Windows suite.
- Окреме оновлення seed скриптом `scripts/bootstrap-self-hosted.sh` потребує Linux, бо seed є ELF.

Окремий бенчмарк `self_hosted_generations` працює нативно і у Windows, і в Linux x86-64. Він вимірює переходи bootstrap-компілятора та компіляцію/виконання однакових прикладів кожним поколінням; Windows CI зберігає його CSV як артефакт. Linux host потрібен лише для спеціалізованих Linux-перевірок вище. Їхні результати не замінюють нативну збірку й тести Windows; успіх тестів Windows не означає, що Linux-only перевірки були виконані. Точні межі описані в [тестах](../tests/README.uk.md), [самозбірці](SELF-HOSTING.uk.md) і [бенчмарках](COMPILER-BENCHMARKS.uk.md).

## Межі платформи

Основна ціль цього посібника — Windows x86-64 із PE. Підтримка інших архітектур Windows, кросзбірки та всіх API модуля `system` не заявляється. `anu run` виконує нативний код із правами поточного користувача й не є ізольованим середовищем.
