# Звіт про поріг переходу до AVX2 для заповнення на Windows

## Хост і методика

- Дата: 2026-12-28.
- Хост: Gigabyte H170-Gaming 3, Intel Core i5-6400, 4 ядра та 4 логічні процесори.
- ОС: Windows 11 Pro, збірка 26300.
- `Win32_ComputerSystem.HypervisorPresent`: `False`.
- Бенчмарк виявив AVX2. Прив’язку процесу до CPU не задавали.
- Шлях Windows зібрав PE-виконувані файли через Rust-hosted CLI `anu.exe` і запускав скалярне заповнення `u32` та захищене dispatch-ом AVX2-заповнення `i32`. Це вимірює Windows PE-backend, а не Linux self-hosted компілятор шостого покоління.
- Для кожного з 23 розмірів було 5 розігрівів і 25 вимірювань. Одне вимірювання виконує щонайменше 2 000 000 записів елементів або 512 заповнень. Час включає запуск згенерованого виконуваного файла й перевірку його виводу; це не ізольований вимір пропускної здатності інструкцій.

## Результати

AVX2 із dispatch мав нижчу медіану часу для 19 із 23 розмірів. Для 8 елементів скалярний шлях показав 69,356 нс/заповнення, а AVX2 — 56,226 нс/заповнення (відношення scalar/AVX2 — 1,234x). Для 16 384 елементів медіани становили відповідно 12 600,977 і 11 676,953 нс/заповнення (1,079x).

Цей прогін не визначає стабільний поріг переходу зі скалярного шляху до AVX2: AVX2 уже виграє на найменшому виміряному розмірі, але скалярний шлях трохи швидший для 1 024, 2 048, 3 072 та 8 192 елементів. Великі розриви між максимумом і медіаною також свідчать про шум планування (наприклад, скалярний шлях для 4 096 елементів). Не змінюй поріг dispatch і не заявляй про загальне прискорення на підставі одного прогону.

Межі: це дані Anu Windows PE backend, а не докази цільового профілю CML із [задачі #69](https://github.com/juv4uk/anu/issues/69). Результат не змінює політику dispatch; подальшу роботу над шостим поколінням Anu відстежує [задача #780](https://github.com/juv4uk/anu/issues/780).

Сирі дані: [`benches/results/avx2-fill-crossover-windows-i5-6400-2026-12-28.csv`](../../benches/results/avx2-fill-crossover-windows-i5-6400-2026-12-28.csv).

Повторний запуск у Windows x86-64 з кореня репозиторію:

```powershell
cargo build --release --locked --bin anu
$targetDirectory = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { '.\target' }
$env:ANU_BENCH_COMPILER = (Resolve-Path (Join-Path $targetDirectory 'release\anu.exe')).Path
cargo bench --locked --bench avx2_fill_crossover -- --samples 25 --warmups 5 --output target\avx2-fill-crossover-windows.csv
```
