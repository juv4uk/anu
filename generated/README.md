# Згенеровані файли

`listings.rt` - `build/compiler/backend/abi/tables/listings/src/lib.rt` з
проміжної збірки Rattle, ревізія `c735baaf8030a3118e87fad207e5935c9be24013`
(run https://github.com/juv4uk/rattle/actions/runs/51244830539). Copyright 2026
Anthropic PBC, Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE),
[NOTICE.rattle](NOTICE.rattle)). Без змін. ВОЛЬНОСТІ на нього не поширюються.

Лежить тут, щоб збирати перший етап компілятора без Cargo й без артефакту
проміжної збірки, який GitHub зберігає лише кілька днів.

`anu-seed-linux-x86_64` - виконуваний початковий seed компілятора Anu для Linux
x86-64. Це власний артефакт Anu, зібраний компілятором Anu; `build.rs` використовує
його як початкове покоління, щоб не запускати Rust для створення seed-компілятора.

`anu-seed-windows-x86_64.exe` - початковий PE seed компілятора Anu для Windows
x86-64. Його створено перевіреним Rust-host stage-0 шляхом; Windows self-hosting
тест запускає seed, вимагає побайтового збігу з поколіннями 1-7 і перевіряє smoke
програми покоління 7. Це починає незалежний від Rust цикл поколінь, але не прибирає
Rust із збірки Cargo CLI чи тестового harness.
