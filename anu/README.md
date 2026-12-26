# Дослідження Rattle

> **Repository language / Мова репозиторію:** English first, Ukrainian second. Anu is built primarily for AI agents; keep project documentation and task text English-first, then add Ukrainian explanations for the owner. Use ordinary Ukrainian Cyrillic, not transliteration. This does not authorize changing Anu's syntax or alphabet. See [docs/LANGUAGE-POLICY.md](../docs/LANGUAGE-POLICY.md).

> **Мова репозиторію:** спочатку англійська, потім українська. Anu створюється передусім для ШІ-агентів; документацію й задачі оформлюй англійською, після чого додавай українське пояснення власникові. Українську пиши кирилицею, без транслітерації. Це не дозволяє змінювати синтаксис чи абетку Anu. Див. [docs/LANGUAGE-POLICY.md](../docs/LANGUAGE-POLICY.md).


Чи тримаються заявлені можливості Rattle, якщо перевірити їх запуском.

Компілятор - чужий твір (Copyright 2026 Anthropic PBC, Apache 2.0). Досліджується
артефакт, який AHAPXICT зібрав власним конвеєром у форку
https://github.com/juv4uk/rattle; він лежить у `sens/compiler/external/rattle`.
Теки `cml`, `sens` і `rattle` мають бути поруч.

## Запустити свою програму

Тільки Linux x86-64. З PowerShell на Windows:

```powershell
wsl -d kali-linux -- bash /mnt/c/Users/juv4u/Documents/GitHub/cml/anu/rattle.sh /mnt/c/Users/juv4u/Documents/GitHub/cml/anu/hello.rt
```

Збірка йде без доказів, тому **починайте файл з `#![dialect(Rust)]`**.

## Що показали досліди

Скрипт `perevirka.sh`, повний вивід - `rezultaty.txt`.

| Обіцянка | Результат |
|---|---|
| помилки з пам'яттю не компілюються | так, відхилено всі 5 прикладів |
| повторна збірка менш як 100 мс | так, 6-11 мс, але на крихітній програмі |
| швидкість виконуваного коду | решето: `-O3` 2,6 с проти 2,3 с у `gcc -O3 -march=native` |
| без доказів і без `dialect(Rust)` | **захисту під час роботи нема**: читання й запис за межею, переповнення проходять мовчки |
| без доказів із `dialect(Rust)` | усі три випадки зупиняються з панікою |

Заміри швидкості на цій машині хитаються: попередній прогін дав 5,7 с проти 5,9 с.
Третій прогін: 2,3 с проти 3,4 с уже на користь Rattle. Висновок тільки один: того самого порядку, що й gcc.

Докази на CI форка (https://github.com/juv4uk/rattle/actions/runs/51300489145):
дві правдиві обіцянки доведені (282 с і 3 с), хибна відхилена.

Не перевірено: порівняння швидкості збірки з `rustc`, великі демонстрації
(zlib, трасувальник променів, переклад Mathlib). Частини стандартної бібліотеки
в upstream позначені як недоведені.

## Дослідний діалект `Checked`

Рідний Rattle з одним увімкненим перемикачем: оператори перевіряються під час
роботи. Латка `dialect-checked.patch` змінює
`rattle/compiler/resolve/src/collect/options.rt` з upstream (Copyright 2026
Anthropic PBC, Apache 2.0; змінений рядок позначено `Modified`).

```powershell
wsl -d kali-linux -- bash /mnt/c/Users/juv4u/Documents/GitHub/cml/anu/checked.sh /mnt/c/Users/juv4u/Documents/GitHub/cml/anu/trap.rt
```

Перший запуск сам будує компілятор (на цій машині близько 4 хвилин), далі
секунди. Потрібні локальні `rattle` та `stage1/stage1.tar.zst` з
`sens/compiler/external/rattle` і форк `rattle` поруч.

Перевірено 2026-12-23, збірка без доказів:

| Приклад | `dialect(Rattle)` | `dialect(Checked)` |
|---|---|---|
| читання за межею | мовчки чуже значення | паніка |
| запис за межею | мовчки переписує сусіда | паніка |
| переповнення `u8` | `0` | паніка |
| ділення на нуль | сигнал процесора без повідомлення | паніка з поясненням |

Суворість рідного Rattle лишається: значення без `Drop` не губиться мовчки, два
змінні посилання відхиляються.

Межі: це перший етап bootstrap без оптимізатора й перевіряльника доказів; у
доведеному режимі діалект не випробувано; сам компілятор не доведений.
