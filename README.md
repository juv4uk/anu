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

# Anu

**Author · Автор:** [AHAPXICT](https://github.com/juv4uk)

**Historical tool-attribution correction · Виправлення історичної атрибуції інструментів:** [owner statement · заява власника](docs/AUTHORSHIP-ATTRIBUTION-CORRECTION-2026-12-23.md).

**A small language for agents · Мала мова для агентів** — अणु, найменше, атом.

## Repository language / Мова репозиторію

**English is primary; Ukrainian is second.** Anu is designed primarily for AI agents, so the README, technical documentation, agent instructions, and task/PR text use English first. Add a complete Ukrainian explanation second so the owner can understand the work. See [the language policy](docs/LANGUAGE-POLICY.md).

**Англійська — основна, українська — друга.** Anu створюється передусім для ШІ-агентів, тому README, технічні документи, інструкції та задачі спочатку оформлюються англійською. Після них додається повне українське пояснення для власника.

This is a documentation rule, **not** permission to change Anu's syntax or alphabet. Do not transliterate Ukrainian into Latin or introduce Latinized Anu syntax without the owner's explicit decision.

Це правило документації, **а не** дозвіл змінювати синтаксис чи абетку Anu. Не транслітеруй українську латинкою й не вводь латинізований синтаксис Anu без прямого рішення власника.

[English](#english) · [Українська](#українська) · [Куди подівся cml](#старий-компілятор-cml-переїхав-у-sens)

## English

**Anu is a language you can read in full. That is why it can be checked.**

> **25 December 2026: the Anu compiler compiled itself.** It is written in Anu and
> emits x86-64 machine code with no C, assembler or linker; the second generation
> matched the first byte for byte. [Record and how to check it](anu/SAMOZBIRANNIA.md) (Ukrainian).

It now builds every example in the repository (`anu.py build`); what it cannot
build yet it refuses with `not yet supported`.

**Language reference:** [English description](anu/ZVIT.en.md) · [Український опис](anu/ZVIT.md).

Anu is a subset of Rust designed on Wirth's principles: every Anu program is a
Rust program. One thing has one way to be written, nothing happens silently, and
the language describes itself (`python anu/anu.py help`).

From the repository root `cargo build --release` builds the Anu compiler and
`cargo test` runs all its tests (Python and `rustc` are needed).

A refusal names the line and column, shows the line and says what to write
instead. Overflow, division by zero and out-of-bounds access stop the program.
Overflow stops it when `anu` or `compiler.anu` builds the program; with plain `rustc -O`
add `-C overflow-checks=on`, or it wraps silently.
Requirements and promises written as plain `assert!` can be proved with Rattle (a
separate language, Apache-2.0). A proof covers only what the `assert!`s say;
`compiler.anu` itself is not proved. [How Anu and Rattle compare](anu/PORIVNIANNIA.md)
(Ukrainian). Status: research draft.

**The old `cml` compiler has moved to SENS.** The multi-target compiler for SENS
moved, with its whole history, to
[SENS, folder `compiler/`](https://github.com/juv4uk/sens/tree/main/compiler) on
22 December 2026, and lives on there. Its code and [old page](docs/CML.md) remain
here because other repositories still refer to them; it is no longer built or
checked automatically here. This repository was
previously named `juv4uk/cml`; it is now about Anu.


## Українська

Anu - підмножина мови Rust за принципами Вірта: кожна програма на Anu є
програмою Rust. Одна дія - один спосіб запису, нічого мовчазного, і все про себе
мова каже сама.

**Anu — мова, яку можна прочитати цілком. Тому її можна перевірити.**

> **25 грудня 2026: компілятор Anu зібрав сам себе.** Він написаний на Anu,
> пише машинний код x86-64 без C, асемблера й компонувальника; друге покоління
> збіглося з першим байт у байт. [Як це було і як перевірити](anu/SAMOZBIRANNIA.md).

```powershell
python anu/anu.py help
```

```powershell
python anu/anu.py check anu/core/01-variables.anu
```

```powershell
python anu/anu.py anu/core/01-variables.anu
```

Потрібні Python і `rustc`.

- **Свій компілятор** `compiler.anu` (`python anu/anu.py build програма.anu`) пише
  програму Linux x86-64 без C й асемблера; збирає всі приклади репозиторію.
  [Що вміє й чого ще ні](anu/CORE.md#компілятор).
- **`help`** - увесь опис: звіт, граматика, чого нема і як писати замість того,
  бібліотека, робочі приклади.
- **Відмова** називає рядок і стовпець, показує сам рядок і радить, як написати.
  Мова повідомлень англійська, українська - за `CORE_LANG=uk`.
- **Переповнення, ділення на нуль, вихід за межі** зупиняють програму. `as`,
  `unsafe`, `match`, власних макросів у мові нема. Переповнення зупиняє, коли
  програму збирає `anu` чи `compiler.anu`; голому `rustc -O` додайте
  `-C overflow-checks=on`, інакше воно пройде мовчки.
- **Доведення.** Вимоги й обіцянки процедур, записані звичайним `assert!`,
  перевіряє [Rattle](anu/verify/README.md) (чужа мова, Apache-2.0). Так знайдено
  пропущену вимогу в черзі з програми агента, яка пройшла 211 лабіринтів.
  Доведено лише те, що записано в `assert!`; компілятор `compiler.anu` так не доведений.
- **[Повний перебір](anu/perebir/README.md):** для малих чисел Anu перевіряє кожен вхід
  без винятку, десятки мільйонів за секунду-дві. Це доказ без жодного доказувача.
- **Виміряно:** [опис і повідомлення в токенах](anu/CORE.md),
  [агент пише з самого опису](anu/agent-test/README.md).

[Що гарантовано і чому доводиться вірити](anu/MEZHI.md) ·
[Anu і Rattle: у чому сила кожної](anu/PORIVNIANNIA.md).

З кореня репозиторію `cargo build --release` збирає компілятор Anu, а `cargo test`
запускає всі його проби (потрібні Python і `rustc`).

Стан: дослідна чернетка. Тести й порівняння двох перевірників - це перевірки, а не
доведення всієї мови. Докладно: [CORE.md](anu/CORE.md),
[ADR-007](docs/decisions/2026-12-23-rattle-core-subset.md),
[ADR-008](docs/decisions/2026-12-24-agent-language-properties.md).

### Старий компілятор cml переїхав у SENS

`cml`, компілятор для SENS на кілька цілей (C/CPU, CUDA, FPGA, x86_64, WASI),
22 грудня 2026 разом з усією історією переїхав у
[SENS, тека `compiler/`](https://github.com/juv4uk/sens/tree/main/compiler). Там
він і живе далі. Тут лишилися його код та [стара сторінка](docs/CML.md), бо на
них ще посилаються інші репозиторії; тут він уже не збирається й сам не
перевіряється (опис старої збірки - `Cargo.cml.toml`). Цей репозиторій раніше звався `juv4uk/cml`;
тепер його справа - Anu.

## Ліцензія та походження

**Авторство.** Авторська робота в цьому репозиторії є виключно роботою AHAPXICT. Автор не дозволяє применшувати його внесок у розвиток наук і технологій або приписувати його роботу машині чи іншій людині.

**Authorship.** The authored work in this repository is solely the work of AHAPXICT. The author does not permit belittling this contribution to science and technology, or attributing the work to a machine or to another person.

**Машини не є суб'єктами авторства.** AI-модель, агент або програмний інструмент не має суб'єктності й не може бути автором чи співавтором. Його назва в історичному Git trailer `Co-authored-by` не створює авторства, частки авторства або прав на твір. Авторська робота власника — робота AHAPXICT; інструменти є лише засобами її створення.

Оригінальні авторські матеріали CML поширюються під [ВОЛЬНОСТЯМИ](LICENSE). Це не змінює ліцензій Cargo-залежностей, upstream-коду, форків, vendored-компонентів чи інших сторонніх матеріалів: кожен зберігає власні copyright, LICENSE, SPDX та NOTICE. Точний перелік і scope зафіксовано в [THIRD-PARTY-NOTICES.md](docs/THIRD-PARTY-NOTICES.md).

ВОЛЬНОСТІ — короткий людяний текст про свободу користування, вивчення, зміни й творення нового, взаємність волі, свободу наступників і прагнення зменшувати залежність. Їхні переваги — зрозумілість, стислість, етична послідовність і відсутність надмірної бюрократичної мови. Усе сказано в самому LICENSE; не домислюйте того, чого в ньому немає.

Повна [політика ВОЛЬНОСТЕЙ](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md) обов'язкова для агентів і всіх змін. Наша авторська робота — ВОЛЬНОСТІ; чужі матеріали — під їхніми власними умовами.

Cargo dependencies `wgpu`, `pollster`, `cudarc` та інші залежності зберігають задекларовані MIT OR Apache-2.0 або інші upstream-умови; див. [THIRD-PARTY-NOTICES.md](docs/THIRD-PARTY-NOTICES.md).

Власник відкликав машинну атрибуцію, зафіксовану в історичних трейлерах. Самі старі повідомлення комітів поки не переписані; підтверджені записи наведено в [заяві власника для цього репозиторію](docs/AUTHORSHIP-ATTRIBUTION-CORRECTION-2026-12-23.md) та [центральному реєстрі](https://github.com/juv4uk/pravda/blob/master/docs/AUTHORSHIP-CORRECTIONS-2026-12-23.md).
