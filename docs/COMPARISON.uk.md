<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

[English version](COMPARISON.md)
# Anu і Rattle: у чому сила кожної

*English: what Anu does better than Rattle, what Rattle does better than Anu, with numbers and sources.*

> **Rattle можна довести. Anu можна зрозуміти.**

Rattle - чужа мова (Copyright 2026 Anthropic PBC, Apache 2.0). Ми її поважаємо,
досліджуємо і вживаємо для доказів. Стан на 26.12.2026.

## У чому сильніша Anu

| Що | Anu | Rattle |
|---|---|---|
| Розмір компілятора | один файл, [3791 рядок](../language/compiler.anu) | понад мільйон рядків `.rt` у 4858 файлах, разом із доказами |
| Збірка без доказів: вихід за межі масиву, переповнення | програма **завжди зупиняється** | у рідному діалекті проходить **мовчки**; зупиняє в `dialect(Rust)` |
| Скільки способів записати одну дію | один | багато, як у Rust |

**Чому це важить.** Компілятор, який можна прочитати від початку до кінця, людина
може перевірити сама, без віри на слово. Це міра Вірта.

Розмір не міряє вміння: Rattle вміє значно більше, а `language/compiler.anu` перевіряє лише
частину типів. Решту перевіряє `rustc`, і його рядків у таблиці нема.

## У чому сильніша Rattle

| Що | Rattle | Anu |
|---|---|---|
| Доказ правильності | доводить програму аж до машинного коду | сама не доводить; умови з `assert!` віддає на доказ Rattle |
| Сам компілятор | переклад із MIR у машинний код доведено; першому кроку, від тексту до MIR, доводиться вірити | не доведений, перевірений пробами |
| Швидкий код | оптимізатор рівня `-O3` | `language/compiler.anu` тримає значення на стеку, оптимізатора нема |
| Широта | велика бібліотека, потоки, SIMD | мале ядро |

Ми [атакували Rattle](https://github.com/juv4uk/anu-rattle/blob/main/ataky/README.md)
тисячами брехливих обіцянок і випадкових програм. Станом на 25.12.2026 не зламали.

## Разом вони сильніші

Вибирати не треба. Програму пишуть простою мовою Anu, а вимоги й обіцянки
процедур, записані звичайним `assert!`, [перевіряє Rattle](../tests/verification/README.md).
Проста мова зверху, сильний доказ знизу.

## Звідки числа

- **3791 рядок:** `language/compiler.anu` на коміті `8c7d0e25`. Файл живий, число зміниться:

  ```powershell
  (git show 8c7d0e25:anu/compiler.anu).Count
  ```

- **Понад мільйон (1 017 444) рядків, 4858 файлів:** усі `.rt` у `rattle/compiler`
  на коміті [`964c98a0` у juv4uk/anu-rattle](https://github.com/juv4uk/anu-rattle/tree/964c98a009c6a0d360878e6400a96a7dd45be063),
  з порожніми рядками, коментарями, доказами й пробами.
- **Мовчазний вихід за межі:** [../research/evidence/rattle-validation-2026-12-23.txt](../research/evidence/rattle-validation-2026-12-23.txt), розділ 2, прогін
  23.12.2026; пояснення в [../README.md](../README.md).
- **Чого Anu не гарантує:** [GUARANTEES.uk.md](GUARANTEES.uk.md). Відомі межі Rattle:
  [THREAT_MODEL.md](https://github.com/juv4uk/anu-rattle/blob/main/rattle/docs/THREAT_MODEL.md).
