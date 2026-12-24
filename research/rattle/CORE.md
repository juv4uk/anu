# Мале ядро за принципами Вірта

Підмножина мови Rust, яку визначають звіт і граматика, а не компілятор
([ADR-007](../../docs/decisions/2026-12-23-rattle-core-subset.md)). Почалося з
напряму «Rattle Core» з досліджень AHAPXICT в ecosystem.

Статус: чорновик.

- **Що означає** кожна конструкція: [ZVIT.md](ZVIT.md).
- **Яка її форма:** [hramatyka.ebnf](hramatyka.ebnf). Еталонний перевірник читає
  саме цей файл, тож граматика й еталон розійтися не можуть.

## Мова про себе

Одна команда видає повний опис: граматику, чого нема і як писати замість того,
читання вводу та вісім робочих прикладів. Репозиторій агентові читати не треба.

```powershell
python C:/Users/juv4u/Documents/GitHub/cml/research/rattle/core_check.py --opys
```

## Правило допуску (з профілю W0, §3)

Конструкція входить, лише якщо: її поведінку можна коротко визначити повністю;
для її задачі нема другої конструкції; видно, у що вона перетворюється; для
неї можна сформулювати правила, які перевіряються.

## Приклади

| Тема | Приклад |
|---|---|
| константи, `let`, перетворення `u64::from` | [01](core/01-zminni.rt) |
| процедури, `&mut`, `return` | [02](core/02-protsedury.rt) |
| `if`, `while` | [03](core/03-keruvannia.rt) |
| записи | [04](core/04-zapysy.rt) |
| масиви фіксованої довжини | [05](core/05-masyvy.rt) |
| модулі | [06](core/06-moduli.rt) |
| процедурний параметр | [07](core/07-protsedurnyi-parametr.rt) |
| читання вводу й друк тексту через [systema.rt](systema.rt) | [08](core/08-chytach.rt) |
| числа з вводу, масив у записі | [10](core/10-stek-i-chysla.rt) |

## Що обрізано 2026-12-23

`for` (лишився `while`), останній вираз як результат (лишився `return`), бітові
дії та зсуви, присвоєння крім `= += -=`, скорочений запис поля. Додано
`u64::from(x)` замість `as`, який мовчки обрізає числа.

## Перевірка

Все на `rustc` (Windows чи Linux):

```powershell
python C:/Users/juv4u/Documents/GitHub/cml/research/rattle/testy.py
```

Запустити власну програму:

```powershell
python C:/Users/juv4u/Documents/GitHub/cml/research/rattle/core.py C:/Users/juv4u/Documents/GitHub/cml/research/rattle/core/01-zminni.rt
```

Другий компілятор, Rattle (лише Linux):

```powershell
wsl -d kali-linux -- env CORE_KOMPILIATOR=rattle python3 /mnt/c/Users/juv4u/Documents/GitHub/cml/research/rattle/testy.py
```

## Чи вірити компілятору

[fuzz.py](fuzz.py) будує випадкові програми й окремо рахує в Python, що вони
мусять надрукувати і на якій дії зупинитися. Охоплено цілі типи, дії `+ - * / %`,
порівняння, `if`, `while`, масив, `from`, виклики процедур, записи та їх копії,
позики `&mut`, `assert!`. Модулі, рекурсія й текст тут не перевіряються.

```powershell
wsl -d kali-linux -- bash -c "cd /mnt/c/Users/juv4u/Documents/GitHub/cml/research/rattle && env CORE_KOMPILIATOR=rattle python3 fuzz.py 300 1"
```

Скільки це триває (міряно 24.12.2026): у CI крок `testy.py` з Rattle - 302 с, з
`rustc` - 20 с на Linux і 90 с на Windows (майже весь цей час - компіляція). Складання самого Rattle - 199 і 94 хв.
На ПК власника тести з Rattle 24.12 близько 04:20 не вклалися в 10 хвилин.

## Доведення

[dokaz.py](dokaz.py) перекладає програму ядра для Rattle: перші `assert!`
процедури стають вимогами до того, хто викликає, а `assert!` перед останнім
`return імʼя;` - обіцянками, якими той користується. Приклади й межі -
[dokazy](dokazy/README.md). Працює в CI (Linux).

## Два перевірники

[core_check.py](core_check.py) - еталон, що читає граматику з файла.
[09-perevirnyk.rt](core/09-perevirnyk.rt) - перевірник, написаний самим ядром;
він приймає власний текст. [zvirka.py](zvirka.py) 2026-12-23 звірила їх на 6032
програмах, з них 3000 випадково породжені з граматики: розбіжностей у вироку й
номері рядка - 0. Це свідчення на цих входах, не доведення.

**Межі:** перевіряється форма, імена й наявність `main`; типи й позики
перевіряє компілятор. Компілятор сам по собі заборонене приймає: межу тримає
`core.py`.
