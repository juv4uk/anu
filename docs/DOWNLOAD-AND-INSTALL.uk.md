# Завантаження та встановлення Anu

[English version](DOWNLOAD-AND-INSTALL.md)

Anu публікує попередні пакети компілятора для Linux і Windows x86-64. Відкрий [GitHub Releases](https://github.com/juv4uk/anu/releases) і завантаж найновіший попередній реліз. Обери:

- `anu-vX.Y.Z-linux-x86_64.tar.gz` для Linux x86-64. Його зібрано на Ubuntu 24.04; старішим дистрибутивам може знадобитися сумісна версія glibc.
- `anu-vX.Y.Z-windows-x86_64.zip` для Windows x86-64.

Кожен пакет містить CLI `anu`, вихідний код компілятора й бібліотек Anu, опис мови та ліцензійні повідомлення. CLI містить компілятор і стандартний модуль точних раціональних чисел; для запуску не потрібні Cargo чи Rust toolchain. Вихідні файли надані для ознайомлення; цей компактний пакет не обіцяє можливості перебудувати з нього всі backend-и або цільові платформи.

## Linux

Розпакуй архів і запусти виконуваний файл із його каталогу:

```sh
tar -xzf anu-vX.Y.Z-linux-x86_64.tar.gz
cd anu-vX.Y.Z-linux-x86_64
./anu help
./anu check /path/to/program.anu
./anu run /path/to/program.anu
```

## Windows

Розпакуй ZIP-архів і запусти CLI у PowerShell:

```powershell
Set-Location .\anu-vX.Y.Z-windows-x86_64
.\anu.exe help
.\anu.exe check C:\path\to\program.anu
.\anu.exe run C:\path\to\program.anu
```

CLI компілює програми в нативні Linux ELF або Windows PE для відповідної платформи. `anu run` виконує машинний код із правами поточного користувача. Це не sandbox; не запускай недовірені програми.

## Перевірка архіву

Завантаж `SHA256SUMS` із того самого релізу поруч з архівом. У Linux виконай `sha256sum -c SHA256SUMS`. У Windows PowerShell порівняй результат `Get-FileHash -Algorithm SHA256` для архіву з його рядком у `SHA256SUMS`.

Anu — експериментальний дослідницький проєкт. Специфікація мови є чернеткою, а компілятор поки не забезпечує повну перевірку типів чи production-гарантії безпеки. Див. [опис мови](reference/language.uk.md), [гарантії та обмеження](GUARANTEES.uk.md) і відповідні англійські версії.
