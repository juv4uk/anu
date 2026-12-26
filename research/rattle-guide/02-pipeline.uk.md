<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

[English version](02-pipeline.md)
Описаний код: Rattle, Copyright 2026 Anthropic PBC, Apache-2.0, коміт `964c98a009c6a0d360878e6400a96a7dd45be063`.

# Середина конвеєра Rattle: від команди до MIR і далі

Шляхи нижче відносно `rattle/compiler/`, якщо не сказано інше. Це опис за читанням коду; нічого не збиралося й не запускалося.

## 1. Коротка схема

```text
rattle КРОК ...                      cli/rattle/src/main.rt:59
  -> Arguments::parse                cli/src/arguments.rt:238
  -> Session (один крейт)            driver/src/session.rt:42
       load: файли і модулі          driver/src/modules.rt:338
       resolve + константи           driver/src/scope.rt:122
       check: пачки елементів        driver/src/outputs.rt:251
         типи        (typeck)        driver/src/passes/typing.rt:24
         elaborate -> типізоване тіло  elaborate/src/lib.rt:176
         borrowck                    driver/src/passes/borrows.rt:26
         lower -> MIR                driver/src/passes/lowering.rt:57
  -> MIR: у файл, в інтерпретатор, у бекенд або в доведення
```

`syntax`, `resolve`, `typeck`, `traits`, `types`, `known`, `backend`, `proving` лежать поза цим розділом.

Обсяг тек (рядки `.rt` разом із тестами): cli 10,7 тис., driver 25,8 тис., elaborate 36,7 тис., lower 14,5 тис., mir 4,7 тис., borrowck 30,5 тис., body 7,6 тис., interpreter 13,5 тис., engine 2,3 тис.

## 2. `cli`: команда

Чотири програми ділять одну бібліотеку (`cli/src/lib.rt:4`):

- `cli/rattle/` - повна команда: компілює, оптимізує, доводить, інтерпретує;
- `cli/bootstrap/` - лише кроки компіляції, без оптимізатора й антт (`cli/bootstrap/src/main.rt:4`);
- `cli/verified/` - компілятор-фільтр без зовнішнього коду, має власну специфікацію;
- `cli/listing/` - для повторної перевірки вердикту.

Правило: один запуск - один крок для одного крейта, розклад кроків робить Bazel. Виняток - `build`.

Кроки (`Step`, `cli/src/arguments.rt:152`): `build`, `interface`, `codegen-interface`, `shims`, `mir`, `bodies`, `export`, `object`, `imports`, `link`, `interpret`, `expand`, `logic`, `contracts`, `theorem`, `typing`, `verdict`, `test-list`. Розгалуження - один `match` у `cli/rattle/src/main.rt:95`.

Корисні деталі:

- `main` запускає роботу в окремому потоці з більшим стеком (`cli/rattle/src/main.rt:45`);
- паралельно за замовчуванням працює тільки `build`, інші кроки беруть один потік;
- файли між кроками: інтерфейс, макети (codegen interface), MIR, тіла, об'єкт; заголовок відмовляє файлу від іншого компілятора (`cli/src/header.rt:4`);
- відкриття крейта для будь-якого кроку - одна функція `load` (`cli/src/steps.rt:408`): читає інтерфейси залежностей, створює `Session`, вантажить файли;
- крок `mir` - це `session.check` і запис усіх пачок одним `Unit` (`cli/src/steps.rt:121`).

## 3. Режими: з доказами й без

### Без доказів

- `build NAME=ROOT[,DEPENDENCY]...` компілює й лінкує все в одному процесі. «It checks no proof, so it gives no verdict» (`cli/rattle/src/build.rt:4`). Наприкінці друкує нагадування (`build.rt:167`).
- Виконуваний файл без вердикту вимагає прапорця `--unproved`: і `build`, і `link` (`cli/src/arguments.rt:648`, `:661`). Для інших кроків цей прапорець - помилка.
- `build` не приймає `--spec`, `--antt`, `--contracts`, `--tests` та інші опції доведень (`arguments.rt:374`).
- `--incremental` і `--watch` є тільки в `build`.

Рівні оптимізації (`cli/rattle/src/config.rt`, гілки в `build.rt:88-99`):

| рівень | що робить |
|---|---|
| dev (типово) | спеціалізує узагальнений код (ліміт `--fuel`), інлайнить дрібне, розподіляє регістри |
| `-O3` | усі проходи; з `--whole-program` - усі крейти разом; `--profile` |
| `--baseline` | без оптимізацій; для розкрутки й тестів компілятора |

### З доказами

Порядок кроків (`cli/rattle/src/proofs.rt`, `bazel/proofs.bzl`):

1. `logic` - перевіряє логіку у теку (`proofs.rt:39`);
2. `contracts` - перевіряє `specs/` крейта (`proofs.rt:77`);
3. `theorem` - перевіряє `proofs/`, пише теорему разом з MIR (`proofs.rt:315`);
4. `typing` - перевіряє типи MIR теореми; якщо пропущено, це зробить вердикт (`proofs.rt:466`);
5. `verdict` - з'єднує теореми крейтів і компілює саме доведений MIR (`proofs.rt:513`, `cli/rattle/src/proved.rt:31`).

`theorem --trial` повідомляє, що не доведено, і не пише теореми; `--only PREFIX` доводить лише названі функції та їхні залежності (довідка в `arguments.rt`).

`verdict --mir` замість виконуваного файлу пише MIR для `verified compile`. Для програм із зовнішнім кодом є умовний вердикт: контракти чужих функцій стають аксіомами, і вони друкуються (`proofs.rt:582`).

### `verified`: компілятор із власною заявою

```text
verified mir NAME=ROOT[,DEPENDENCY]... < sources.tar | verified compile --unproved > program
```

Кроки розділені навмисно: «so that the MIR is in the claim. Nothing else says what the source means» (`cli/verified/src/main.rt`). `mir` не має специфікації (`front.rt:4`); `compile` має `ensures ... Compiles` (`back.rt:18`). Вхід - ustar-архів, який розбирає сама програма (`front.rt`, `unpack`).

### Що довірене

`rattle/docs/THREAT_MODEL.md`: доведення стосуються MIR, тому передню частину (джерело -> MIR) прийнято на довіру. Перевірник позик і генератор доказів не довірені, бо їхній результат перевіряє AnTT. Без доказів, за тим самим документом, навіть безпечний код може псувати пам'ять. У `THREAT_MODEL_DETAILS.md:285` є список відомих помилок передньої частини.

## 4. `driver`: один крейт як набір запитів

`Session` тримає джерело крейта й усе обчислене з нього (`driver/src/lib.rt:4`). Головні виходи (`driver/src/outputs.rt`): `interface` (:49), `check_declarations` (:148), `check` (:161), `object` (:193); тіла для оптимізатора - `driver/src/bodies.rt:26`.

**Шари.** Кожен вихід будує ключі шар за шаром і зупиняється на першому шарі з помилками, бо пізніші проходи вважають, що помилок немає (`outputs.rt:6`).

**Ключі** (`driver/src/query.rt:37`): `Batch` (вхід), `Text`, `Mir`, `Mentions`, `Code` для пачки; `Layout`, `Header` для окремого елемента; спільні `Imported`, `Generators`, `Owners`, `MadeUp`.

**Пачка** - кілька елементів одного файлу, бо кожен запит має сталу ціну, а елементи короткі (`driver/src/batch.rt:4`). Ім'я пачки - її перший елемент.

**Константи розв'язуються раундами.** Заголовку на кшталт `[u8; SIZE]` потрібне значення, а тіло перевіряється лише після всіх заголовків. Тому в заголовку стоїть замінник, і тіло, якому він потрібен, падає до наступного раунду (`driver/src/constants.rt`, вступний коментар).

**Значення констант рахує інтерпретатор** на тому самому MIR: потрібне знижується на вимогу, поза рушієм (`driver/src/evaluate.rt:4`, `Run` на `:127`).

### Шлях одного елемента

1. `lower_batches` веде кілька елементів етапами, щоб код проходу вміщався в кеш процесора (`driver/src/passes/stages.rt:4`, `:125`). Усе, що залежить від порядку, - в останньому етапі.
2. `check_body` (`driver/src/passes.rt:327`) запускає перевірку типів тіла і повторює її, доки не відомі значення const-аргументів та відкриті `dyn`.
3. `check_text` (`passes/typing.rt:24`) розбирає тіло й викликає `typeck::check`.
4. `elaborate_checked` (`passes.rt:422`) робить із типізованого дерева типізовані тіла.
5. `check_borrows` (`passes/borrows.rt:26`): спершу «допуск» (`known`, перевірка, що тіло коректне), потім `borrowck`.
6. `lower_code` (`passes/lowering.rt:57`) викликає `lower` і дістає MIR.

Залежності «тіло потребує число, число потребує інший елемент» виконує не рекурсія, а явна машина задач `Task` (`passes/demands.rt:4`, `:60`).

Дві речі виправляються **повторним проходом після невдачі** (`demands.rt:256`): не розгорнутий макрос у тілі - розгорнути й перевірити знову; помилка позики, яку лікує винесення значення в статичну пам'ять (promotion), - увімкнути винесення й повторити (`next_promotion`; те саме в `checked_bodies`, `passes.rt`).

## 5. `engine`: інкрементність

Невеликий загальний рушій запитів (2,3 тис. рядків) (`engine/src/lib.rt`):

- `Engine::set` задає вхід, `build` добудовує цілі (`engine/src/engine.rt:64`, `:127`);
- запит читає тільки через `Reader`, який записує прочитане (`reader.rt:54`);
- **запит ніколи не чекає**: бачить неготовий ключ, повертає `Pending` і запускається знову пізніше. Тому запити не вкладаються на стеку і не потребують замків;
- збірка йде хвилями: усі готові слоти пробуються паралельно, потім результати записуються (`wave.rt:56`, `:170`);
- перевикористання червоно-зеленим способом: якщо прочитане не змінилося, запит не запускається; якщо запустився й дав те саме значення, це не зміна (`update.rt:53`, `:94`, `:119`);
- режим `OneShot` не записує читання зовсім, `Incremental` записує (`memo.rt:14`);
- цикл залежностей шукається тільки коли ціль застрягла (`cycle.rt:48`).

Автори прямо пишуть, що доведено відповідність чистій збірці, а обсяг повторної роботи, відсутність зависань і поведінку циклів лише тестовано (`engine/src/lib.rt`). Окремо в `driver/src/scope.rt:4` є TODO: те, що оновлення імен нічого не пропускає, лише тестоване.

## 6. `elaborate`: типізоване дерево -> типізовані тіла

Найбільша тека. Задум (`elaborate/src/lib.rt:4`): один обхід пише **чернетку** з тимчасовими змінними, перевірками зразків і звільненням кожної змінної на кожному виході з області; а те, як чернетка користується кожним місцем, потім вирішує, що захоплює замикання, які частини знищуються і де живе кожна змінна.

- `elaborate` (`elaborate/src/lib.rt:176`) -> `write_all` (:202) -> `Walk::function` (`walk/functions.rt:59`) -> `add_bodies` (:250) -> `Emitter::emit` (`emit.rt:137`).
- Результат `Elaborated` (`lib.rt:75`): тіла, нові елементи (типи й impl замикань), рядки, `prove!`-клаузи. Одна функція може дати кілька тіл: власне, замикань, `async`-блоків, виносних статиків.
- Константа чи статик стають функцією без параметрів.
- `derive` (`lib.rt:288`) пише методи, яких ніхто не писав (`Clone`, `Default`, порівняння, `Hash`, `drop`).

Підтеки: `walk/` (вирази, `match`, виклики; робота тримається на купі, щоб не переповнити стек, `walk/tasks.rt`), `draft/` (області й виходи), `drops/` (чи повна кожна частина там, де її звільняють; відмова губити лінійну структуру), `frame/` (що зберігає future між `await`), `exhaustive/`, `decisions.rt` (вибір гілок вкладеними `switch`), `closures/`, `derived/`, `context/`, `writer/`, `emit/`.

## 7. `body`: мова між проходами

Типізоване тіло - те, що `elaborate` віддає перевірнику позик, генератору доказів і `lower` (`body/src/lib.rt`).

- Усі оператори лежать в одному масиві, а посилання - малі числові дескриптори всередині функції.
- `Statement` (`body/src/statement.rt`): `Assign`, `Call`, `Write`, `Unpack`, `Replace`, `Drop`, `Scope`, `Branch`, `Switch`, `Block`, `Loop`, `Exit(n)`, `Return`, `Unreachable`, `Await`, `Note`.
- `Operand` = `Copy` | `Move` | `Constant`; `Callee` - функція, метод свідка (witness), метод `dyn`, непрямий виклик.
- `Note` - кроки без дії під час виконання, потрібні перевірнику позик і доказам (`Mention`, `Ends`, `Freeze`, `Reserve` ...).
- `Home` (`function.rt:23`): змінна в локалі (без адреси), на стеку або в кадрі coroutine.
- `Writer` пише тіло згори вниз (`writer.rt:52`); `Ranged` (`ranged.rt:42`) - тіло, чиї дескриптори вже перевірено, тож далі перевірок меж не треба.

Керування структуроване: лише вкладені тіла та `Exit(n)`, без графа базових блоків і `goto`.

## 8. `borrowck`

Переміщення, змінність, позики й часи життя, по одній функції (`borrowck/src/lib.rt`, `borrowck/README.md`). Нічого не змінює.

- `Scratch` (`lib.rt:89`) тримає три аналізатори `walk`, `moves`, `loans` і повторно використовує пам'ять. Вхід - `check` (:134) або `check_admitted` (:169).
- Для кожного тіла, починаючи з найглибших замикань (`check_all`, `:223`): `Moves::run`, потім `analyze` (:282): обхід фактів, обіцянки, проєкції, позики.
- **Переміщення** - один обхід; на кожне місце в області один байт прапорців: не присвоєне, повне, переміщене, розпаковане, закріплене (`moves.rt:40`). Цикл повторюється, лише якщо його голова дізналася нове. Де саме перемістили, шукається повторним обходом тільки для повідомлення про помилку (`moves/blame.rt`).
- **Позики**: спершу кожна перевіряється так, ніби всі потоки діють на кожному кроці (швидко); лише та, що не пройшла, йде по шляхах (README, пункт 1).
- Замикання передає свої вимоги вгору функції, яка його створила (`closures.rt`).
- Якщо є помилки, все тіло перевіряється ще раз у м'якшому режимі `unheld` (`check_tested` у `lib.rt`): спершу пробують суворе правило, потрібне доказам.
- `solve_item` (`lib.rt:67`) віддає знайдені часи життя генератору доказів.
- README окремо перелічує, де перевірник суворий і де поблажливий проти звичного.

## 9. `lower` і `mir`

`lower` перетворює типізовані тіла й елементи на MIR і, за заявою коду, доведений щодо `compiler/body/specs` (`lower/src/lib.rt`). Приймає лише допущене крейтом `known`.

- Входи (`lower/src/entries.rt`): `function` (:38), `coroutine` (:62), `static_item` (:125), `item` (:163), `built_ins` (:290). Результат - `Lowered`: функції й декларації (`context.rt:52`).
- Окремі частини: `emitter/` (оператори, місця, drop-прапорці, кадр coroutine), `erasure*` (типи джерела -> терми MIR), `openings*` (`dyn`), `upcasts.rt`, `statics.rt` (статик має бути з літералів і конструкторів без керування).
- Коли константу треба обчислити, `Pending::lower` спершу пробує згорнути її статично, а інакше віддає функцію інтерпретатору (`driver/src/evaluate.rt`).

`mir` - як MIR зберігається (`mir/src/lib.rt`): елемент - один рядок байтів, тож копіювати, порівнювати й зберігати дешево; проходи бачать тільки звичайні `enum`.

- `Function` (`mir/src/item.rt:30`): узагальнення, параметри, результат, змінні (параметри першими), точка входу, тіло.
- `Statement` (`mir/src/body.rt:45`): `Assign`, `Store`, `Call`, `Cond`, `Switch`, `Block`, `Loop`, `Exit`, `Return`, `Abort`, `WithStorage`, `WithWitness` та інші. Знову структуроване керування.
- `Operand` (`rvalue.rt:16`) - лише `Copy` або константа. `Place` (:53) - вказівник, тип і список проєкцій. `Rvalue` (:77) - арифметика, окремі види приведення (`TruncatingCast`, `SaturatingCast` ...), `Load`, `AddressOf`.
- `AbortKind`: відмова програми й переповнення стеку, купи, типів, таблиць.

## 10. `interpreter`

Інтерпретатор MIR, «to be read beside `logic/semantics`» (`interpreter/src/lib.rt`). Дві ролі: крок `interpret` і обчислення констант.

- `Program` збирає MIR усіх крейтів; `run` виконує від `main` (`program.rt:25`, `:80`), `compute` рахує значення статика (`:86`).
- `Options` (`run.rt:16`): `seed` визначає всі вибори, тож запуск повторюваний; дозволені системні виклики; ліміт кроків.
- Пам'ять - блоки з походженням вказівника (`machine/memory.rt`); потоки, атоміки й гонки моделюються (`machine/history.rt`).
- Несправність (`Fault`) друкується зі стеком: потік, функція, шлях оператора.
- Крок `interpret` вимагає `main` без параметрів і з результатом `u8` (`cli/rattle/src/interpret.rt`, `can_be_main`).

## 11. Далі після MIR

- `bodies` / `export` / `object` - MIR для оптимізатора й оптимізований об'єкт. Такий об'єкт «no theorem covers» і приймає його тільки `link` (`cli/rattle/src/bodies.rt:4`).
- `build` віддає об'єкти чи тіла бекенду (`cli/rattle/src/build.rt:88`).
- `theorem` перетворює MIR на зобов'язання доведення (крейт `prover`, не читався).
- `verdict` бере MIR із файлів теорем і будує з нього виконуваний файл через `backend::build` (`proved.rt:147`).

## Що дешевого може взяти мала мова Anu

Це пропозиції, а не перевірені зміни. Anu не має власного компілятора, тож йдеться про перевірник і скрипти.

1. **Перевіряти шарами і зупинятися на першому шарі з помилками** (`driver/src/outputs.rt:6`). Агент не отримує наслідкових помилок. Припущення: `../../tools/core_check.py` можна так упорядкувати; його код для цього розділу не читався.
2. **Позначати в самому запуску, чи щось доведено.** Rattle без `--unproved` не дає виконуваного файлу без вердикту і друкує нагадування. Для `anu.py` досить одного рядка «не доведено» після звичайного запуску.
3. **Швидка спроба доведення.** `theorem --trial --only ІМ'Я` показує недоведене без повної теореми. Припущення: `../../tools/dokaz.py` зможе це використати; як саме він запускає Rattle, не перевірялося.
4. **Інтерпретатор MIR як ще один свідок для `../../tools/fuzz.py`.** Крок `interpret` повторюваний за `--seed` і називає місце несправності; `main` Anu мусив би мати вигляд, який приймає `can_be_main`. Припущення: це дешевше за повну компіляцію; не міряно.
5. **Структуроване керування з `Exit(n)` як єдине проміжне подання** (`body`, `mir`). Якщо Anu колись знижуватиме код сама, без графа блоків це найпростіше: `while`, `if`, `return` лягають напряму.

## Що не читано

Жодного `.antt` (специфікації й доведення) і жодних тестів не читано. Твердження «доведено» тут переказують коментарі коду та доки. Нічого не запускалося.

Прочитано повністю або майже повністю (деінде з пропуском рядків `ghost`/`requires`/`ensures`):

- cli: `rattle/src/main.rt`, `rattle/src/interpret.rt`, `rattle/src/config.rt`, `src/lib.rt`, `verified/src/{main,front,back,options}.rt`, `bootstrap/src/main.rt`;
- driver: `lib.rt`, `front.rt`, `passes.rt`, `passes/{bodies,typing}.rt`;
- engine: `lib.rt`, `engine.rt`, `entries.rt`, `update.rt`, `wave.rt`, `cycle.rt`, `memo.rt`;
- `elaborate/src/lib.rt`, `body/src/{lib,statement}.rt`, `mir/src/{lib,body,rvalue,item}.rt`, `lower/src/{lib,context}.rt`, `borrowck/src/lib.rt`, `borrowck/README.md`, `interpreter/src/{lib,run,program}.rt`.

Переглянуто частинами: `cli/src/{arguments,steps}.rt`; `cli/rattle/src/{proofs,build,bodies}.rt` та початки `build/{round,schedule}.rt`; `driver/src/{session,query,outputs,batch,evaluate,constants,scope}.rt`; `driver/src/passes/{demands,stages,borrows,lowering}.rt`; `engine/src/reader.rt`; `body/src/function.rt`; `lower/src/entries.rt`; `borrowck/src/moves.rt`; початок `THREAT_MODEL.md`; фрагменти `bazel/{proofs,rules}.bzl`.

Лише перелік файлів і вступні коментарі (код не читано): решта `elaborate/`, `lower/`, `borrowck/`, `body/`, `interpreter/`, `driver/` (зокрема `back/`, `callees`, `codegen_interface`, `imports`, `macros`, `modules`, `testing`).

Не відкривалися: `cli/listing` (крім початку `main.rt`), `cli/header`, більшість `cli/rattle/src/build/`, `sources.rt`, `inputs.rt`, `hosted.rt`, `testing.rt`; `engine/src/{queries,rules,schedule,store,interner,boxed,key}.rt`.
