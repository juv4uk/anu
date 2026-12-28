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

Для набору Windows потрібен pinned runner Rattle-Wins-11. Перед `cargo test` задай `RATTLE_WINDOWS_RUNNER` шляхом до `bin\rattle-run.ps1` у теці встановленого kit. Наприклад, вкажи шлях, куди розпаковано kit. CI завантажує реліз `v0.1.0-win` і перевіряє SHA-256 перед тестуванням. Набір порівнює всі 17 спільних fixtures між Anu та Rattle-Wins-11, включно зі статусом процесу, stdout і stderr. Rattle запускається з `--unproved`: порівняння виконання у Windows не доводить програми.

Тести Windows також перевіряють заголовок і нативне виконання PE, сім побайтово однакових self-hosted PE-поколінь після Rust-bootstrap, точну раціональну арифметику, консольний ввід/вивід Windows і доступ до аргументів командного рядка. Сьоме покоління компілює й запускає smoke-програми з керуванням потоком, масивами, AVX2-заповненням, AVX2-копіюванням та дробами. Спільне порівняння з `rustc` також запускається на Windows там, де його підтримує test target.

## Дослідницькі перевірки лише для Linux

Linux залишається підтримуваною платформою сумісності та досліджень, але для звичайної розробки Anu на Windows він не потрібен. Такі процеси поки залежать від Linux x86-64 і запускаються у Linux CI:

- ELF seed у репозиторії та ланцюжок відтворюваної Linux ELF самозбірки/збірки із семи поколінь. Для Windows окрема семипоколінна PE-регресія самозбірки працює в нативному Windows test job.
- Контракти доказів Rattle та розширене Linux-порівняння ELF seed, поколінь Anu 1–7, `rustc` і Linux Rattle. Windows kit запускає fixtures з `--unproved` і не може замінити формальні докази.
- Повний міжкомпіляторний бенчмарк.
- Окрема перебудова seed скриптом `scripts/bootstrap-self-hosted.sh` і регресії Linux-лімітів ресурсів.

Окремий бенчмарк `self_hosted_generations` працює нативно і у Windows, і в Linux x86-64. Він вимірює переходи bootstrap-компілятора та компіляцію/виконання однакових прикладів кожним поколінням; Windows CI зберігає його CSV як артефакт. Linux host потрібен лише для спеціалізованих Linux-перевірок вище. Їхні результати не замінюють нативну збірку й тести Windows; успіх тестів Windows не означає, що Linux-only перевірки були виконані. Точні межі описані в [тестах](../tests/README.uk.md), [самозбірці](SELF-HOSTING.uk.md) і [бенчмарках](COMPILER-BENCHMARKS.uk.md).

## Межі платформи

Основна ціль цього посібника — Windows x86-64 із PE. Підтримка інших архітектур Windows, кросзбірки та всіх API модуля `system` не заявляється. `anu run` виконує нативний код із правами поточного користувача й не є ізольованим середовищем.
