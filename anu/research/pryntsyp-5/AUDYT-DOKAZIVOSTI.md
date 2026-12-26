<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->
# Аудит доказовості матеріалів п’ятого принципу

**Зріз:** `juv4uk/anu@764044eb264dac8c9d15a95dbcd094dad0c07276` (гілка `master`, до цього аудиту).
**Обсяг:** лише читання матеріалів `anu/research/pryntsyp-5/` та зіставлення з чинним описом Anu. Початкові файли, компілятор, тести, ліцензія й історія не змінювалися.

Позначки означають:
- **Підтверджено** — є прямий файл, код або зафіксована відповідь, що підтверджує саме це твердження.
- **Припущення** — у джерелі це прямо подано як здогад або виведено з непрямих ознак.
- **Не перевірено** — доказу для висновку в доступних матеріалах немає.
- **Не публікувати** — поле містить приватні дані середовища; його значення навмисно не повторюється.

## 1. Збережена довідка `anu_help.txt`

**Підтверджено:** файл є знімком довідки, а не джерелом правил мови. Чинний `core_check.py` збирає довідку з `ZVIT.md`/`ZVIT.en.md`, `hramatyka.ebnf`, таблиць відмов і порад, бібліотеки та прикладів (`[core_check.py:618–654](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/core_check.py#L618-L654)`). Саме тому знімок треба звіряти з цими джерелами, а не використовувати як незалежний контракт.

**Підтверджено:** виробничі правила граматики в знімку й чинному `hramatyka.ebnf` збігаються після вилучення пояснювального коментаря та нормалізації пробілів: обидва тексти мають однаковий нормалізований блок правил (1681 символ). Пояснювальні коментарі різняться мовою та формулюванням; це не розбіжність самих продукцій.

**Підтверджено — текстова розбіжність:** у знімку, рядок 9, коротше описано початок програми й коментарі. Чинний `[ZVIT.en.md:9–10](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/ZVIT.en.md#L9-L10)` додатково фіксує відсутність результату в `main`, заборону вкладених блокових коментарів і продовження рядка через зворотну скісну риску. Ці уточнення не відображені в збереженому рядку довідки.

**Підтверджено — пропущені уточнення:** знімок у розділі модулів (`[anu_help.txt:141–152](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_help.txt#L141-L152)`) не містить правила, що `use` пишеться лише на верхньому рівні файла; воно є в чинному `[ZVIT.en.md:150](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/ZVIT.en.md#L150)`. Чинний звіт також пояснює, що перевірник форми не вимагає `assert!` у кожній процедурі та що доказ не поширюється на `main` (`[ZVIT.en.md:125–144](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/ZVIT.en.md#L125-L144)`).

**Підтверджено:** знімок описує перевірку позик під час компіляції ([anu_help.txt:61–66](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_help.txt#L61-L66)); це відповідає звичайному шляху через `rustc`. [MEZHI.md:23](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/MEZHI.md#L23) та [35–38](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/MEZHI.md#L35-L38) підтверджують, що самозбірний `compiler.anu` позик не перевіряє й перевіряє лише частину типів. Опис має розрізняти два шляхи збирання.

**Не перевірено:** знімок стверджує, що надто великий локальний масив зупиняє програму зі станом «stack exhausted» (`[anu_help.txt:83–84](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_help.txt#L83-L84)`). Чинний `[MEZHI.md:42–43](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/MEZHI.md#L42-L43)` не дає такої повної гарантії для всіх меж стека й пам’яті. Без окремої проби це формулювання не слід трактувати як доведену гарантію.

## 2. Технічний профіль агента

| Місце | Статус | Висновок |
|---|---|---|
| `[anu_tech-characteristics.md:5–8](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L5-L8)` | **Не перевірено** | Назву й версію моделі приписано середовищу, але знімка відповідного заголовка, конфігурації чи іншого відтворюваного свідчення в матеріалах немає. |
| `[anu_tech-characteristics.md:10–12](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L10-L12)` | **Припущення** | Виробника виведено із загального знання про клас моделей; твердження про власника репозиторію як виробника моделі змішує власника середовища з виробником моделі. Це не встановлений факт. |
| `[anu_tech-characteristics.md:14–16](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L14-L16)` | **Припущення** | Розмір контексту оцінено за назвою варіанта й непрямими ознаками; сам текст визнає, що точне значення невідоме. Число не використовувати як характеристику. |
| `[anu_tech-characteristics.md:18–28](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L18-L28)` | **Не перевірено** | Переліки інструментів, MCP і форматів є самозвітом. Журнал не містить доказу кожного інструмента. Окремо підтверджено лише роботу над довідкою та програмою `counter.anu` (див. розділи 3–4). |
| `[anu_tech-characteristics.md:30–32](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L30-L32)` | **Підтверджено** | Дослід датований 25.12.2026 у README. **Не перевірено:** окрема межа знань моделі не має самостійного середовищного свідчення. |
| `[anu_tech-characteristics.md:34–38](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L34-L38)` | **Не публікувати** | Містить ідентифікатори локальної системи й середовища. Їх не повторюю та не використовую як публічний опис агента. |
| `[anu_tech-characteristics.md:40–43](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L40-L43)` | **Підтверджено** | Українська як робоча мова узгоджується з мовною настановою репозиторію. **Не перевірено:** здатність вільно працювати іншими мовами. |
| `[anu_tech-characteristics.md:45–57](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L45-L57)` | **Підтверджено** | Більшість названих конструкцій можна звірити з довідкою та `ZVIT`. **Не перевірено:** твердження «повністю розібрав» лишається самозвітом; окремого журналу прочитання немає. |
| `[anu_tech-characteristics.md:59](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L59) та [63–66](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/anu_tech-characteristics.md#L63-L66)` | **Припущення** | Внутрішнє представлення та можливості інструментів описано як здогад. **Не перевірено:** межі запуску без цільових тестів. |

## 3. Журнал повідомлень

**Підтверджено:** перше повідомлення про дослід і подальший запит повного звіту відображені в `[message-log.txt:1–7](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/message-log.txt#L1-L7)`; ці самі події є в [ecosystem#160, коментарях 8058843085 і 8058862561](https://github.com/juv4uk/ecosystem/issues/160#issuecomment-8058862561). Відправлення повного звіту відображене в рядку 3 та підтверджене [коментарем 8058910059](https://github.com/juv4uk/ecosystem/issues/160#issuecomment-8058910059).

**Підтверджено:** відповідь співрозмовника про те, що `counter.anu` приймається й рахує правильно, є в [ecosystem#160, коментарі 8058929103](https://github.com/juv4uk/ecosystem/issues/160#issuecomment-8058929103). У ній також було прохання точніше відокремити перевірені характеристики від здогадів і звірити кожну заявлену прогалину довідки з конкретним розділом.

**Не перевірено як повний журнал:** файл закінчується незавершеними «наступними кроками» (`[message-log.txt:9–11](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/message-log.txt#L9-L11)`) і не містить пізнішого повідомлення про завершення уточнень — [ecosystem#160, коментар 8059063853](https://github.com/juv4uk/ecosystem/issues/160#issuecomment-8059063853). Отже, він правдиво фіксує частину листування, але не є повним журналом усієї розмови.

## 4. Програми досліду та перевірки

- **`counter.anu` — підтверджено частково.** Код читає байти та рахує розділення лише за пробілом, LF, TAB і CR; рядки рахує за LF (`[counter.anu:4–5](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/counter.anu#L4-L5) та [10–27](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/counter.anu#L10-L27)`). [README.md:17–19](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/README.md#L17-L19) стверджує, що програма працювала, а відповідь у #160 підтверджує прийняття й правильний підрахунок. Однак самі три вхідні набори та три повні виходи в матеріалах не збережені; число запусків незалежно не відтворене.
- **`longest_word.anu` — не перевірено незалежно.** Код рахує довжини послідовностей байтів, розділених ASCII-пробілами, LF, TAB і CR (`[longest_word.anu:4–7](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/longest_word.anu#L4-L7) та [10–34](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/longest_word.anu#L10-L34)`). Заява README про правильний результат не супроводжується вхідними даними, очікуваним виходом або окремою пробою.
- **`binary_search.anu` — підтверджено лише форму реалізації.** Поточний файл читає ключ і список із вводу, використовує прапорець `found` і обмежує список 64 елементами (`[binary_search.anu:1–4](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/binary_search.anu#L1-L4) та [20–47](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/binary_search.anu#L20-L47)). README описує перевірки крайніх, середніх, відсутніх і порожніх значень, але відповідні входи/виходи не збережені. Сортування вхідного списку не перевіряється; воно є передумовою алгоритму.
- **`print_ff.anu` — підтверджено, що завдання не виконано.** Файл друкує сталий рядок `FF`, а не перетворює число 255 (`[print_ff.anu:1–4](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/print_ff.anu#L1-L4)); це прямо визнано в README (`[README.md:21–29](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/README.md#L21-L29)`).
- **Покриття CI — не перевірено для дослідних прикладів.** Поточний `testy.py` обходить `core/`, `semantics/`, `core/errors/` і `core/forbidden/` (`[testy.py:98–105](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/testy.py#L98-L105)); окремого включення `research/pryntsyp-5/` у цей набір у зазначеному коді немає. Тому не можна подавати ці дослідні файли як автоматично перевірені основним набором Anu.
- **`language-convenience-assessment.md` — не використовувати як доказ про Anu.** Назва й зміст прямо описують CML, Lisp, FPGA, WASI та старі CML-файли (`[language-convenience-assessment.md:1–7](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/language-convenience-assessment.md#L1-L7) та [24–50](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/language-convenience-assessment.md#L24-L50)); README також попереджає про цю невідповідність (`[README.md:3–5](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/research/pryntsyp-5/README.md#L3-L5)).

## 5. Підсумок

**Підтверджено:** збережена граматика має той самий набір продукцій, що й чинний [hramatyka.ebnf](https://github.com/juv4uk/anu/blob/764044eb264dac8c9d15a95dbcd094dad0c07276/anu/hramatyka.ebnf); журнал містить підтверджені початкові повідомлення та відповідь про `counter.anu`; `print_ff.anu` справді не виконує перетворення числа.

**Припущення:** ідентифікація моделі/виробника, оцінка розміру контексту та неперевірені характеристики інструментів.

**Не перевірено:** повні повторні запуски прикладів, точні результати всіх описаних сценаріїв, межі стека й покриття дослідних прикладів у CI.

**Не публікувати:** значення локального середовища з розділу 7 технічного профілю. Початкові матеріали залишено без змін.

### Зафіксовані джерела на момент аудиту

- `anu` source HEAD: `764044eb264dac8c9d15a95dbcd094dad0c07276`.
- `ZVIT.en.md`: `f506f6c7d4e8ece4e1f326daaa130f5f4868d941`.
- `CORE.md`: `052ec6596fd5f043774bb63c9599187bba941ba5`.
- `MEZHI.md`: `4cf2697c89129ff6688f6bb4490c7a4c76cff5cb`.
- `hramatyka.ebnf`: `a8ecb920599800c5ff623848cd1d9999c1b64945`.
- `core_check.py`: `89508c56f87f18f337e7f6fb4b9136762eda97ad`.
- `testy.py`: `c9dc6042f6157ba8962e9f6e550aefb9d70f128a`.
- Вихідні матеріали досліду: залишені незміненими; їхні blob SHA зафіксовані у Git на час цього аудиту.
