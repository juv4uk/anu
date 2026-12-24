# Зразки WASI-модулів cml (2026-12-24)

`ім'я.lisp` - вихідний текст, `ім'я.wasm` - модуль, `ім'я.out` - вивід,
`ім'я.code` - код виходу.

| Зразок | Команда | Що перевіряє |
|---|---|---|
| d1-cond | `cml wasi-sens` | D1, EQ, COND |
| cons-cond | `cml wasi-sens` | CONS, COND |
| int | `cml wasi` | ціле i64 |

Складено: cml `2fedc8b8`, `zig cc` 0.16.0 (`-target wasm32-wasi -s
-Wl,-z,stack-size=1048576`), не `wasi-sdk`, яким складає CI.

Перевірено: `ecosystem/scripts/wasm-spilne.sh` - рівень witness, той самий
вивід у `wasmtime` 51.0.0 і `wsm_wasi_run` (wsm-desktop `2ea2e4b22`).
