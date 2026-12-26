# Звіт малого ядра Rattle

Мале ядро - підмножина мови Rattle. Кожна його програма є програмою Rattle з
діалектом `Checked`. Форму визначає `hramatyka.ebnf`, значення - цей звіт.

## 1. Програма

Перший рядок: `#![dialect(Checked)]`. Програма складається з констант, записів,
процедур, модулів і `use`. Виконання починається з `fn main()` без параметрів.
Коментарі: `//` і `/* */`.

## 2. Типи

| Тип | Значення |
|---|---|
| `i8 i16 i32 i64 isize` | цілі зі знаком |
| `u8 u16 u32 u64 usize` | цілі без знаку |
| `bool` | `true`, `false` |
| `[T; N]` | N значень типу T; N відоме під час компіляції |
| ім'я запису | поля запису |
| `&T`, `&mut T` | позика: читати; читати й міняти |
| `fn(A, B) -> R` | процедура як значення |

Тип числа краще писати явно: `5u32`, `let x: u64 = 5;`.

`b'a'` - один знак ASCII як число типу `u8` (`b'\n'`, `b'\''`, `b'\x41'`).
Пиши `c == b'('`, а не `c == 40`. Окремого типу знаків нема.

## 3. Значення і позики

`let` дає значенню ім'я; міняти можна лише `let mut`. Повторний `let` з тим
самим ім'ям заводить нове значення.

Числа, `bool` і масиви чисел копіюються: зміна копії не міняє оригінал.

Запис мусить мати `#[derive(Drop)]` або `#[derive(Clone, Copy, Drop)]`, інакше
компілятор не дасть його позбутися. З `Copy` запис копіюється; без `Copy` він
передається, і старе ім'я вживати вже не можна.

`&mut x` дозволяє процедурі міняти `x`. Поки є змінна позика, інших позик того
самого значення не може бути; порушення відхиляється під час компіляції.

## 4. Дії

Від найслабших: `||`; `&&`; порівняння `== != < > <= >=` (без ланцюжків); `+ -`;
`* / %`; одномісні `- ! * & &mut`. `||` і `&&` не обчислюють правий бік, якщо
відповідь уже відома. Ділення цілих відкидає дробову частину до нуля:
`-7 / 2 == -3`, `-7 % 2 == -1`.

Переповнення, ділення на нуль і вихід за межі масиву **зупиняють програму** з
поясненням. Мовчазних заміщень нема. Те саме з `-x` і `x / -1` для
найменшого числа зі знаком. Число, що не вміщується в тип, і переповнення в
`const` не компілюються.

Стек обмежений (`ulimit -s`, типово 8 МіБ). Надто глибока рекурсія чи завеликий
локальний масив зупиняють програму («стек вичерпано», код 133); чужу пам'ять
вона не псує.

## 5. Перетворення чисел

`u64::from(x)`: лише в тип, який вміщує всі значення `x` (наприклад `u8` у
`u64`). Звуження й зміну знаку компілятор відхиляє. `as` у ядрі нема, бо він
мовчки обрізає: `300 as u8` дає 44. `usize` у `u64` цим способом не
перетворюється.

## 6. Інструкції

- `let [mut] x [: T] = e;`
- `x = e;`, `x += e;`, `x -= e;` - у змінну, поле, елемент масиву чи `*x`.
- `f(a, b);` - виклик.
- `if умова { } else if умова { } else { }`
- `while умова { }` - єдиний цикл.
- `return e;` - єдиний спосіб вернути значення. Процедура з `->`, яка може
  закінчитися без `return`, не компілюється.
- `println!("текст {x} {}", e);` - друк рядка; значення стають на місце `{}` чи
  `{ім'я}`. Друкуються числа й `bool`; байт друкується як число. Надрукувати
  байт як знак чи прочитаний текст як текст ядро не вміє.

`if` - інструкція, а не вираз. Літерал запису не можна писати в умові.
Рекурсія дозволена.

## 7. Модулі

`mod m { pub fn f() {} }` ховає все, що не позначене `pub`. `use m::f;` робить
ім'я доступним. Кожне вжите ім'я мусить бути оголошене в тому самому файлі.

## 8. Читання вводу

`use systema::chytaty;` - `chytaty(&mut buf)`, де `buf: [u8; 65536]`, читає весь
ввід і повертає кількість байтів (`usize`). Більший ввід зупиняє програму.
Модуль дописується сам, оголошувати його не треба. Символів і рядків як значень
нема: порівнюй байти з `b'x'` або бери рядок байтів `b"..."` (його значення -
`[u8; N]` під `*`).

## 9. Чого звіт ще не визначає

Порядок обчислення аргументів, точну глибину рекурсії, яку вмістить стек. Це свідчення компілятора на прикладах, а не
доведення.

## Граматика

(* Граматика малого ядра Rattle. Це заморожений зразок граматики для історичного досліду.
   "x" - знак чи слово;  NAME NUMBER STRING BYTE BYTES - види лексем;
   [x] - може бути;  {x} - нуль чи більше;  | - або (перша, що підходить);
   ~x - тут літерал запису не можна (умови);  +x - усередині дужок знову можна;
   def - оголошення імені;  ref - ужиток імені, що має бути оголошене у файлі.   *)

program  = "#" "!" "[" "dialect" "(" "Checked" ")" "]" {item} .
item     = derive ["pub"] struct | ["pub"] (const | struct | function | module)
         | "use" ref {"::" ref} ";" .
derive   = "#" "[" "derive" "(" trait {"," trait} ")" "]" .
trait    = "Clone" | "Copy" | "Drop" .
const    = "const" def ":" type "=" expr ";" .
struct   = "struct" def "{" [field {"," field} [","]] "}" .
field    = ["pub"] NAME ":" type .
function = "fn" def "(" [param {"," param} [","]] ")" ["->" type] block .
param    = def ":" type .
module   = "mod" def "{" {item} "}" .

type     = "&" ["mut"] type | "[" type ";" expr "]"
         | "fn" "(" [type {"," type} [","]] ")" ["->" type]
         | int | "bool" | ref .
int      = "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" .

block    = "{" {stmt} "}" .
stmt     = "let" ["mut"] def [":" type] "=" expr ";"
         | "while" ~expr block
         | if
         | "return" [expr] ";"
         | "println" "!" "(" STRING {"," expr} ")" ";"
         | call ";"
         | place assign expr ";" .
if       = "if" ~expr block ["else" (if | block)] .
place    = ["*"] ref {"." NAME | "[" +expr "]"} .
assign   = "=" | "+=" | "-=" .

expr     = and {"||" and} .
and      = cmp {"&&" cmp} .
cmp      = sum [("==" | "!=" | "<" | ">" | "<=" | ">=") sum] .
sum      = term {("+" | "-") term} .
term     = unary {("*" | "/" | "%") unary} .
unary    = ("-" | "!" | "*") unary | "&" ["mut"] unary | postfix .
postfix  = primary {"." NAME | "[" +expr "]"} .
primary  = NUMBER | BYTE | BYTES | "true" | "false"
         | int "::" "from" "(" +expr ")"
         | "(" +expr ")"
         | "[" +expr (";" +expr "]" | {"," +expr} [","] "]")
         | call | record | path .
call     = path "(" [+expr {"," +expr} [","]] ")" .
record   = path "{" [init {"," init} [","]] "}" .
init     = NAME ":" +expr .
path     = ref {"::" ref} .
def      = NAME .
ref      = NAME .

## Чого нема і як писати замість того

- ': один знак пиши b'x' (лише ASCII), рядків-значень нема
- as: пиши u64::from(x): лише в ширший тип, звуження нема
- for: пиши while з лічильником
- loop: пиши while з умовою
- break: заведи прапорець bool і перевіряй його в умові while
- continue: обгорни решту тіла циклу в if
- match: пиши if / else if / else
- enum: заведи константи: const NAZVA: u8 = 1;
- impl: пиши звичайні процедури: fn f(x: &mut T)
- trait: єдине узагальнення - процедурний параметр: f: fn(u32) -> u32
- unsafe: unsafe у ядрі нема
- async: async у ядрі нема
- static: пиши const
- type: псевдонімів типів нема; пиши тип повністю
- macro_rules: власних макросів нема; пиши процедуру
- ensures: контракти в ядрі нема: без доказів вони не перевіряються
- requires: контракти в ядрі нема: перевір умову звичайним if
- !: з макросів є лише println!
- |: замикань і бітових дій нема; для процедури оголоси окрему fn

## Як запускати

bash core.sh програма.rt   - перевірити, зібрати, запустити; ввід - зі стандартного входу.
Відмова «поза ядром, рядок N: стовпець M: ...» - від перевірника форми; інші помилки (типи, позики) - від компілятора Rattle.

## Приклади (кожен працює)

### 01-zminni.rt

#![dialect(Checked)]
const MEZHA: u32 = 10;
fn main() {
    let a: u32 = 3;
    let mut b = a;
    b += MEZHA;
    let tak: bool = b > a;
    // перетворення лише в ширший тип
    let shyroke = u64::from(a) + 5000000000;
    println!("{b} {tak} {shyroke}");
}

### 02-protsedury.rt

#![dialect(Checked)]
fn kvadrat(x: u64) -> u64 {
    return x * x;
}
fn zbilshyty(x: &mut u64) {
    *x += 1;
}
fn main() {
    let mut n = kvadrat(7);
    zbilshyty(&mut n);
    println!("{n}");
}

### 03-keruvannia.rt

#![dialect(Checked)]
fn main() {
    let mut suma = 0u32;
    let mut i = 0u32;
    while i < 10 {
        if i % 2 == 0 {
            suma += i;
        } else if i == 7 {
            suma += 100;
        }
        i += 1;
    }
    let mut n = 0u32;
    while n < 5 {
        n += 1;
    }
    println!("{suma} {n}");
}

### 04-zapysy.rt

#![dialect(Checked)]
#[derive(Clone, Copy, Drop)]
struct Tochka {
    x: i64,
    y: i64,
}
fn zsunuty(t: &mut Tochka, dx: i64) {
    t.x += dx;
}
fn main() {
    let mut t = Tochka { x: 1, y: 2 };
    zsunuty(&mut t, 5);
    println!("{} {}", t.x, t.y);
}

### 05-masyvy.rt

#![dialect(Checked)]
fn suma(a: &[u32; 4]) -> u32 {
    let mut s = 0;
    let mut i = 0usize;
    while i < 4 {
        s += a[i];
        i += 1;
    }
    return s;
}
fn main() {
    let mut a = [0u32; 4];
    a[2] = 40;
    a[0] = 2;
    println!("{}", suma(&a));
}

### 06-moduli.rt

#![dialect(Checked)]
mod heometriia {
    pub fn ploshcha(a: u32, b: u32) -> u32 {
        return a * b;
    }
}
use heometriia::ploshcha;
fn main() {
    println!("{}", ploshcha(6, 7));
}

### 07-protsedurnyi-parametr.rt

#![dialect(Checked)]
fn podvoity(x: u32) -> u32 {
    return x * 2;
}
fn zastosuvaty(f: fn(u32) -> u32, x: u32) -> u32 {
    return f(x);
}
fn main() {
    println!("{}", zastosuvaty(podvoity, 21));
}

### 08-chytach.rt

#![dialect(Checked)]
// Перший шматок перевірника, написаний самим ядром: читає програму й перевіряє дужки.
use systema::chytaty;

fn vidkryvna(c: u8) -> bool {
    return c == b'(' || c == b'[' || c == b'{';
}

fn para(vidkryta: u8, zakryta: u8) -> bool {
    return (vidkryta == b'(' && zakryta == b')') || (vidkryta == b'[' && zakryta == b']')
        || (vidkryta == b'{' && zakryta == b'}');
}

fn main() {
    let mut tekst = [0u8; 65536];
    let n = chytaty(&mut tekst);
    let mut stek = [0u8; 256];
    let mut hlybyna = 0usize;
    let mut riadok = 1u32;
    // відкриті лапки рядка чи знака, або 0
    let mut lapky = 0u8;
    let mut u_komentari = false;
    let mut i = 0usize;
    while i < n {
        let c = tekst[i];
        if c == b'\n' {
            riadok += 1;
            u_komentari = false;
        } else if u_komentari {
        } else if lapky != 0 {
            if c == b'\\' {
                i += 1;
            } else if c == lapky {
                lapky = 0;
            }
        } else if c == b'"' || c == b'\'' {
            lapky = c;
        } else if c == b'/' && i + 1 < n && tekst[i + 1] == b'/' {
            u_komentari = true;
        } else if vidkryvna(c) {
            stek[hlybyna] = c;
            hlybyna += 1;
        } else if c == b')' || c == b']' || c == b'}' {
            if hlybyna == 0 || !para(stek[hlybyna - 1], c) {
                println!("зайва дужка, рядок {riadok}");
                return;
            }
            hlybyna -= 1;
        }
        i += 1;
    }
    if hlybyna > 0 {
        println!("незакритих дужок: {hlybyna}");
    } else {
        println!("дужки в порядку, рядків: {}", riadok - 1);
    }
}
