# Мова: мале ядро Rattle

Підмножина мови Rattle (Rust-подібна), кожна програма починається з `#![dialect(Checked)]`.

## Граматика

Перевірник малого ядра Rattle: приймає лише те, що є в граматиці нижче.

    program = "#![dialect(Checked)]" {item}
    item    = [derive] ["pub"] (const | struct | fn | mod) | use
    derive  = "#[derive(" ("Clone"|"Copy"|"Drop") {"," ...} ")]"      (лише перед struct)
    const   = "const" name ":" type "=" expr ";"
    struct  = "struct" name "{" {["pub"] name ":" type ","} "}"
    fn      = "fn" name "(" [name ":" type {"," name ":" type}] ")" ["->" type] block
    mod     = "mod" name "{" {item} "}"
    use     = "use" name {"::" name} ";"
    type    = int | "bool" | name | "&" ["mut"] type | "[" type ";" expr "]"
            | "fn" "(" [type {"," type}] ")" ["->" type]
    block   = "{" {stmt} [expr] "}"
    stmt    = "let" ["mut"] name [":" type] "=" expr ";"
            | "while" expr block | "for" name "in" expr ".." expr block | if
            | "return" [expr] ";" | print | expr [assign expr] ";"
    if      = "if" expr block ["else" (if | block)]
    print   = "println!" "(" string {"," expr} ")" ";"
    expr    = двомісні дії над unary;  unary = ["-"|"!"|"*"|"&" ["mut"]] postfix
    postfix = primary {"(" args ")" | "." name | "[" expr "]"}
    primary = число | b"байти" | "true" | "false" | name {"::" name} [літерал запису]
            | "(" expr ")" | "[" expr (";" expr | {"," expr}) "]"

Кожне ім'я мусить бути оголошене в цьому ж файлі, тож Box, Vec і std::
недосяжні. Типи тут не перевіряються: це робить компілятор.

## Правило допуску (з профілю W0, §3)

Конструкція входить, лише якщо: її поведінку можна коротко визначити повністю;
для її задачі нема другої конструкції; видно, у що вона перетворюється; для
неї можна сформулювати правила, які перевіряються.

## Що входить

| Конструкція | |
|---|---|
| константи, `let`, `let mut`; цілі числа й `bool` |
| процедури, параметри-значення, `&mut`, результат |
| `if`, `while`, `for` за цілим діапазоном |
| записи `struct` |
| масиви фіксованої довжини |
| модулі з явними `pub` і `use` |
| один механізм параметризації: процедурний параметр |

| читання вводу: єдині двері назовні, systema.rt |




Модуль `systema` написаний поза ядром (діалект `Rust`, `std::io`): це та вузька
межа, яку огляд пропонує в §9.5. У ньому одна процедура `chytaty`, буфер 64 КіБ;
більший ввід зупиняє програму. Приклад 08 - перший шматок перевірника, написаний
самим ядром: він читає власний текст і перевіряє дужки.

`println!` і `#[derive(Clone, Copy, Drop)]` тут уживані як службові, хоч це
макроси: чи лишати їх у ядрі, ще треба вирішити.

## Що поки поза ядром

Власні узагальнення й trait, власні макроси, async і Pin, SIMD, `unsafe`, FFI,
асемблер, `Box`/`Rc`/`Arc`, діалект `Rust`, `enum`/`match` (кандидат на
повернення), контракти `requires`/`ensures` (окремий шар: без доказів вони не
перевіряються).


Читання вводу: `use systema::chytaty;` - `fn chytaty(buf: &mut [u8; 65536]) -> usize` повертає кількість прочитаних байтів.
