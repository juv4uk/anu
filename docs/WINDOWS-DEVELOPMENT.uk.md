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
cargo clippy --locked --test anu --test rattle_comparison --test rattle_windows_comparison -- -D warnings
cargo test --locked -- --nocapture
```

Порівняння Windows надає перевагу прямій збірці Rattle-Wins-11, якщо `rattle.exe` і `build.ps1` є в одній теці `PATH`. Прямі вихідні файли оголошують `#![dialect(Rust)]` і `#![targets("x86_64-windows")]`; pinned runner сам вибирає ціль Windows і отримує оголошення Rust dialect. Інакше перед `cargo test` задай `RATTLE_WINDOWS_RUNNER` шляхом до `bin\rattle-run.ps1`. CI завантажує реліз `v0.1.0-win`, перевіряє SHA-256 і використовує pinned runner. Порівняння збирає self-hosted PE покоління 1–7, перевіряє їхню побайтову рівність і запускає всі 20 спільних fixtures через Anu CLI, покоління 7, `rustc` та Rattle-Wins-11. Воно також генерує три арифметичні програми з oracle та звіряє їхній вивід усіма цими компіляторами; ще 24 граматичні шаблони й мутації перевіряються Anu CLI, поколінням 7, Anu core checker-ом, `rustc` і Rattle-Wins-11. Перевіряються статус процесу, stdout, stderr, прийняття/відхилення й координати діагностики Anu. Обидва способи збірки Rattle використовують `--unproved`: ці порівняння компіляції й виконання не доводять програми.

Тести Windows також перевіряють заголовок і нативне виконання PE, точну раціональну арифметику, консольний ввід/вивід Windows і доступ до аргументів командного рядка. Окремий self-hosting тест перевіряє сім поколінь та їхні smoke-програми з керуванням потоком, масивами, AVX2-заповненням, AVX2-копіюванням і дробами. Порівняльний harness додатково компілює та запускає ті самі 20 fixtures self-hosted поколінням 7.

## Обслуговування Linux-цілі

Обов'язкові Anu-тести, порівняння компіляторів, форматування й Clippy тепер запускаються у Windows. Linux залишається ціллю релізу: релізний workflow збирає та smoke-тестує ELF. Окремий ручний workflow оновлює Linux seed, бо це ELF-виконуваний файл.

- Формальні контракти Rattle та Linux ELF differential harness зберігаються як окремі дослідницькі засоби й не є обов'язковими CI-перевірками.
- Rattle-Wins-11 запускає приклади з `--unproved`: він дає runtime-порівняння, але не виконує доведення теорем.
- Linux-only resource-limit fixtures залишаються в тестовому коді, але не запускаються обов'язковим Windows suite.
- Окреме оновлення seed скриптом `scripts/bootstrap-self-hosted.sh` потребує Linux, бо seed є ELF.

Окремий бенчмарк `self_hosted_generations` працює нативно і у Windows, і в Linux x86-64. Він вимірює переходи bootstrap-компілятора та компіляцію/виконання однакових прикладів кожним поколінням; Windows CI зберігає його CSV як артефакт. Linux host потрібен лише для спеціалізованих Linux-перевірок вище. Їхні результати не замінюють нативну збірку й тести Windows; успіх тестів Windows не означає, що Linux-only перевірки були виконані. Точні межі описані в [тестах](../tests/README.uk.md), [самозбірці](SELF-HOSTING.uk.md) і [бенчмарках](COMPILER-BENCHMARKS.uk.md).

## Межі платформи

Основна ціль цього посібника — Windows x86-64 із PE. Підтримка інших архітектур Windows, кросзбірки та всіх API модуля `system` не заявляється. `anu run` виконує нативний код із правами поточного користувача й не є ізольованим середовищем.
