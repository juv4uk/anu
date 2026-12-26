<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->
[Ukrainian version](01-frontend.uk.md)

**Inspected code:** Rattle, Copyright 2026 Anthropic PBC, Apache-2.0, commit `964c98a009c6a0d360878e6400a96a7dd45be063`.

# 1. Rattle frontend: from source text to a typed tree

Unless stated otherwise, paths below are relative to `rattle/compiler/`; `file:line` refers to this commit.

**Provenance warning.** Some frontend files are Git links into `rattle/third_party/`: modified code with its own licenses (`rustc` and `rust-analyzer`: MIT or Apache-2.0; `llvm`: Apache-2.0 with LLVM exceptions; see `rattle/NOTICE`). Examples include `syntax/src/parser/expressions.rt`, `syntax/src/operator.rt`, `typeck/src/checker/calls.rt`, and `resolve/src/collect.rt`. On Windows without symlink support, such a file may contain only the target path.

## 1.1. Source language

The language resembles Rust: ownership, `&`/`&mut`, structs, enums, patterns, generics, traits, closures, and `async` (`rattle/docs/GUIDE.md`). The main frontend differences are:

- Contracts `requires`/`ensures`, ghost members, and `prove!`. Text inside their delimiters is AnTT, not executable code (GUIDE, “Contracts”).
- Types are linear by default; `Drop` makes a type affine and `Copy` makes it copyable.
- `str`, `[T]`, and `dyn Trait` are not types; only pointers to them are types.
- Overflow and out-of-bounds access are not checked at runtime; they become proof goals. In `.rs` files or with `#![dialect(Rust)]`, they panic.
- `macro_rules!` and `cfg` exist; procedural macros, `static mut`, and `union` do not (GUIDE, “What is missing”).
- Macros can write contracts with restrictions (`rattle/docs/MACROS.md`): a contract cannot be passed as a macro argument, and `$name` in AnTT text denotes only a number, `true`/`false`, or an item from `specs`.

## 1.2. Overall flow

```text
source file
  -> expansion::erase_in_file       cfg and empty attributes replaced with spaces
  -> syntax::parse_file             items; function bodies are skipped
  -> resolve::resolve_crate         modules, headers, definitions
       (macros expand here)
  -> for each body:
       syntax::parse_body_text      body syntax tree
       typeck::check                names via BodyScope, traits via Solver
  -> typed tree (elaboration follows, outside this chapter)
```

The driver calls these steps at `driver/src/modules.rt:245` (erasure), `driver/src/scope.rt:297` (name resolution), and `driver/src/passes/typing.rt:24` (body checking).

A cross-cutting property: frontend crates have `#![never_panics]`; `syntax` also has `#![total]`. Their code is accompanied by `specs/`, `proofs/`, and `lemmas/`.

## 1.3. `syntax`: lexer and parser

The comment in `syntax/src/lib.rt` says parsing is proved to terminate and, if memory is sufficient, to match the grammar in `specs/`. Span coverage and the exact reported error are only tested.

**Lexer.** `token` (`syntax/src/scan.rt:30`) returns the first token and its length. The first byte selects a string, punctuation, number, or word. Keywords are distinguished from identifiers by a perfect hash (`syntax/src/keyword.rt:102`). Token kinds are in `TokenKind` (`syntax/src/token.rt:7`). `Lexer` reads one token at a time and does not build a token list in advance (`syntax/src/lexer.rt`).

**Parser.** It is recursive descent, with one function per grammar rule. It does not use recursion: rules that may nest push `Task` values (`syntax/src/parser/tasks.rt:25`) onto a heap stack, and one `run` loop (`tasks.rt:123`) executes them. Nesting depth is therefore not limited by the call stack.

**Operators.** Precedence is numeric: `ASSIGNMENT` 1, `RANGE` 2, `COMPARISON` 5, `CAST` 12, `PREFIX` 13 (`syntax/src/operator.rt:49`). `binary(lowest, structs)` (`syntax/src/parser/expressions.rt:51`) parses by precedence. The `structs` flag disables struct literals in a condition so that `{` can start a block.

**Tree.** A dense array of `Node` values (`syntax/src/tree.rt:27`) stores the kind, token, `start`, `len`, first child, and child count. Children are adjacent and the tree is built bottom-up. The rest of the compiler sees typed views from `syntax/src/view/`: `Item`, `Expr`, `Type`, and `Pattern`.

**Entry points.** `parse_file` (`syntax/src/parser.rt:68`) parses items and skips bodies. `parse_body`/`parse_body_text` (`parser.rt:121,132`) parse one body, so bodies are independent. After an error, the file continues at the next item; the first error in the current item is retained (`Parser::failure`, `errors`).

**Errors.** The `Error` enum is in `syntax/src/error.rt`; `Unsupported(Feature)` separately identifies syntax the language does not yet support (such as `...`, reserved words, `union`, and an unnecessary `r#`).

**AnTT text.** The parser does not understand it; it only finds where it ends. Parentheses inside its comments and strings do not count.

## 1.4. `syntax/expand`: macros and `cfg`

A macro consumes tokens and emits tokens (`syntax/expand/src/lib.rt`). Only invocations are replaced; surrounding source remains text because it may contain AnTT.

- **Hygiene.** A macro-written name has a mark; two variables or marks are equal only when their marks are equal. `$crate` remembers its crate. A fragment such as `$x:expr` is wrapped in delimiters and remains one tree.
- **Tokens.** `Token` (`syntax/src/tokens.rt:116`) and name origin `Origin` (`tokens.rt:15`). The result is `TokenBuf`: tokens between source-text ranges (`syntax/src/input.rt:42`); the same parser reads the grammar.
- **Rules.** `rules.rt` reads `macro_rules!`; each pattern is compiled into a small program of `Token`, `Variable`, `Fork`, `Jump`, `Enter`, and `Iterate` steps (`program.rt`).
- **Matching.** `match_rule` (`matcher.rt:71`) follows all rule paths at once, without backtracking, like a finite automaton. The parser usually determines the end of a fragment itself (`fragment.rt:180`).
- **Transcription.** `transcribe.rt`; `Expander::item` (`splice.rt:153`) handles invocation replacement, including nested calls. There are also built-ins such as `format`, `stringify`, and `include_str!` (`built_in*`).
- **Limits.** `Fuel` (`lib.rt`) counts steps. Defaults are a macro depth of 128 and `1 << 22` steps (`limits/src/lib.rt:89,91`).
- **Erasure.** `erase_in_file` (`erase.rt:44`) first removes `cfg` and valueless attributes, then parses and removes items whose conditions are false. It writes spaces, so line numbers do not shift and later passes do not need to know about conditions.

## 1.5. `resolve`: names

The comment in `resolve/src/lib.rt` says that `Definitions` are built from crate headers and dependency interfaces; bodies are read only to find items in them. Headers are resolved in parallel; item naming, imports, field inference, and writing are sequential.

**Order** (`resolve_crate`, `resolver.rt:142`, and `resolve_from` nearby):

1. Load dependencies and read crate configuration.
2. `collect` finds all items and gives them full names (`collect.rt` from `third_party/rust`; `collect/tree.rt` works in parallel by module-tree level).
3. `expand_sites` expands macros (`macros.rt:354`).
4. `resolve_collected` resolves `impl` and `use` names and glob imports, then headers. It runs only after expansion is complete (`resolve_if`, `resolver.rt:454`).
5. `resolve_headers` (`resolver.rt:395`) resolves outlines, types, and functions. Later stages (`resolver/stages.rt`) handle members, fields, `impl`, and field inference.
6. Checks (`check_resolved`, `resolver.rt:478`) produce errors sorted by file and position.

**Main types.**

- `Definitions` (`definitions.rt:54`) contains everything against which bodies are checked.
- `Scope` (`scope.rt:124`) contains generic parameters and known constraints at a point; headers and bodies resolve types in the same way.
- `BodyScope` (`body.rt:45`) resolves names in a body, except local variables: `resolve_type`, `resolve_value`, `enter_block`/`leave_block`, and method lookup.
- `Interface` (`interface.rt:41`) is what other crates see: copies of all reachable items, without source positions or private fields, independent of order.

**Type-field inference** (`inferred.rt`) derives variance, outlives constraints, drop usage, and marker traits. Each answer starts with the best candidate and is reduced until nothing changes.

**Witness search in headers.** A full trait solver cannot run here yet because it needs all headers; therefore `scope/witness.rt` and `scope/search.rt` know only part of the rules.

**Errors.** If item identifiers collide, other errors are discarded because they may be consequences of the collision (end of `resolve_from`, `definitions/paths.rt:298`).

**Updating without a full rebuild.** `update.rt` can apply edits to “simple” functions (not `async`, not `const`, not tests, no items in the body, and no `impl Trait` in the result) without resolving the entire crate again.

## 1.6. `types`: shared type representation

All passes from name resolution through lowering use it (`types/README.md`).

- `Ty` is an index into `Table` (`types/src/table.rt:36,109`). There is no global interner: every item and body has its own table. It is proved that a type's children appear in the table before the type itself.
- Types, constraints, and **witnesses** share one shape: a `Head` (`types/src/head.rt:407`), lifetimes, and children. A witness proves that a constraint holds; the solver searches for it in the same way inference searches for a type.
- Item kinds: `Type`, `Trait`, `Impl`, `Function`, `Alias`, `Const`, `Static`, and `ThreadLocal` (`item.rt:587`).
- `Inference` represents unknown types in one body. An unknown can be `Any`, `Integer`, or `Float` (`inference/unknowns.rt`). `unify` (`inference.rt:668`) makes two types equal and checks occurs; it ignores lifetimes and levels, which are inferred later by borrow checking and proving.
- `default_numbers` (`inference.rt:707`) defaults an unresolved integer to `i32` and a real number to `f64`.
- `Head::Error` equals anything so one error does not cause a chain of others.

## 1.7. `typeck`: checking one body

`check` (`typeck/src/checker.rt:62`) traverses syntax once and makes every cast, borrow, method, and witness explicit. Lifetimes, moves, and mutability belong to borrow checking. `check_value` and `check_number` do the same for constants and numbers in types.

- **No recursion.** A form that must check one part first defers the rest of its work in a context (`checker/steps.rt`). `Checker::form` (`checker.rt:286`) is a large match on expression kind; each family of forms has its own submodule.
- **Bidirectional checking.** `form` receives the expected type `expected` and passes it down.
- **Blocked goals and operators** sleep until at least one unknown changes (`sleepers.rt:33`). The `solve` loop (`checker/goals/solving.rt:27`) alternates goals, operator selection, and deduction; if it cannot finish, it reports a boundary error.
- **At the end**, `finish` (`checker/finish.rt:20`) wakes everything, proves casts and comparisons, applies default types, and reports the first ambiguity. If errors already exist, ambiguities are suppressed because a type may have become ambiguous only as a result of an earlier error. `explain_errors` replaces an error with its cause, including “unsupported”.
- **Result.** A flat typed tree (`tree.rt`: `Expr`, `Pattern`, `Variable` are indices) with `ExprKind` (`node.rt:16`). It already contains `Borrow`, `Reserve`, `Deref`, `OverloadedDeref`, `Cast`, and `Call(Callee, ..)`. `?` becomes a `match` (`checker/control/question.rt`). A tree with errors cannot be elaborated.

## 1.8. `traits`: witnesses and `impl` checking

- A witness is a finite term, so a constraint cannot justify itself (`traits/src/lib.rt`).
- `Solver` (`solver.rt:94`) works within one item; `solve` (`solver.rt:224`) returns `Progress` (`solver.rt:50`): `Solved`, `Stuck` (waiting for an unknown), `Failed`, or `GaveUp` (too deep). Default search depth is 128.
- Witness sources are assumed constraints and supertraits (`assumed.rt`), `impl` entries from the `Impls` index (`impls.rt:35`, `solver/by_impl.rt`), and built-in language rules (`built_in.rt`).
- Several `impl` candidates for one constraint are separated by trial solutions on copies of the unknowns (`solver/rivals.rt`).
- Unlike Rust, an `impl` can be named (`impl Ord for Point as ByX`). The body uses the type's unique default `impl` unless it imports a named one, so a new `impl` can break other crates. `mixing.rt:39` forbids generic code from mixing a named `impl` with others.
- `check.rt:50` checks traits, `impl`, thread-local items, intersections, the orphan rule, and more.
- `traits/held` is a separate crate: it determines whether a hidden future type or `impl Trait` is `Send`/`Sync` based on what it holds.

## 1.9. What Anu could adopt cheaply

These are proposals. Whether any of them already exist in `../../tools/core_check.py` was not checked.

1. **Headers first, bodies second.** The first pass collects all names and signatures; the second checks bodies independently. Declaration order stops mattering, and an error in one body does not hide errors in others.
2. **Distinguish “error” from “not in the language”.** A separate `Unsupported(Feature)` refusal identifies the construct, as in `syntax/src/error.rt`. The agent immediately knows to rewrite it rather than fix it.
3. **Suppress cascading errors.** One error per item; an `Error` placeholder compatible with everything; ambiguities are silent if an error already exists. The agent does not waste time fixing ghosts.
4. **A flat tree with indices.** One array of nodes containing `kind, start, len, first child, child count`. It fits fixed-size arrays without a heap and could suit a checker written in the core itself (the structure of `09-checker.anu` was not read; this is an assumption).
5. **Named limits.** Nesting, file size, and step counts each get their own limit and message instead of a stack overflow. A task stack instead of recursion (`Task` + `run`) is needed only where nesting is genuinely unbounded.

Anu should not adopt macros, type inference, or witness search: its admission rule (`../../docs/CORE.md`) requires a short, complete description of behavior, and Rust's compiler checks Anu types and borrows.

## 1.10. What was not read

**Read in full:** `rattle/docs/GUIDE.md`, `REFERENCE.md`, `MACROS.md`; the `lib.rt` crates `syntax`, `syntax/expand`, `resolve`, `typeck`, `types`, `traits`; `syntax/README.md`, `types/README.md`.

**Read in part** (selected functions, declarations, and comments): `syntax/src` — `parser.rt`, `parser/tasks.rt`, `parser/expressions.rt`, `scan.rt`, `lexer.rt`, `tree.rt`, `tokens.rt`, `error.rt`, `keyword.rt`; `syntax/expand/src` — `rules.rt`, `matcher.rt`, `program.rt`, `fragment.rt`, `splice.rt`, `erase.rt`, `token.rt`, `contracts.rt`; `resolve/src` — `resolver.rt`, `resolver/stages.rt`, `body.rt`, `scope.rt`, `names/imports.rt`, `inferred.rt`, `interface.rt`, `update.rt`, `collect.rt`; `typeck/src` — `checker.rt`, `checker/finish.rt`, `checker/goals/solving.rt`, `node.rt`, `tree.rt`, `sleepers.rt`, `context.rt`; `types/src` — `head.rt`, `table.rt`, `inference.rt`; `traits/src` — `solver.rt`, `held/src/lib.rt`; and a few lines from `driver` and `limits`.

**Not read:** `specs/`, `proofs/`, and `lemmas/` directories and tests in all five crates; most remaining `src` files (including nearly all forms under `typeck/src/checker/`, `resolve/src/headers/`, `resolve/src/definitions/`, the rest of `traits/src`, `types/src/well_formed/`, and `handles/`). Their contents are described only from names, module comments, or documentation. Claims about proofs were taken from comments and READMEs; proofs were not checked, and nothing was built or run.
