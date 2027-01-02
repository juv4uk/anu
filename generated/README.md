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
SHA-256: `25dcbf9b01d73e905c77f5b5ef84f3c5690abde9d183b489d9f2ce953902c24b`.

`anu-seed-windows-x86_64.exe` - початковий PE seed компілятора Anu для Windows
x86-64. Коли зміна компілятора робить seed застарілим, його можна оновити від Rust-host
stage-0 кандидата: Windows bootstrap-скрипт замінює seed лише після побайтового збігу
поколінь 1-7 і успішних smoke-перевірок. Сам Windows self-hosting шлях після seed не
використовує Rust для створення поколінь; Cargo CLI й тестовий harness досі залежать від
Rust.
SHA-256: `be8b6f2c58d00db90d50f6e27216889cd0e4cfdd88a056b36d2d18fdce01c9ec`.
