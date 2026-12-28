<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Module dependency contracts

[Ukrainian version](ARCHITECTURE-CONTRACTS.uk.md)

`architecture/module-dependencies.policy` classifies direct module dependencies with rows of this form:

```text
allow SOURCE TARGET
deny SOURCE TARGET
```

The checker scans `.anu` files below `language/` and `lib/`. A module name is the source path relative to its scan root, without `.anu`; a dependency target is the first module in a qualified, one-line `use module::...;`, `pub use module::...;`, `use crate::module::...;`, or external `mod module;` declaration. Recognized declarations must end with a semicolon on that line. Every detected edge must have one policy row. An omitted edge fails as unclassified, as does a denied edge. Files containing the `#![dialect(Rust)]` marker are skipped because their imports follow Rust rather than Anu module rules.

Run the policy check and its permitted/forbidden/unclassified fixtures with:

```sh
bash scripts/test-module-boundaries.sh
```

The checker reports the source module, target module, file, and line for each edge or violation. The required Windows CI runs the same fixture test.

This is a repository-side, file-level check, not an Anu compiler guarantee. It does not resolve function calls, inspect generated or combined source, distinguish inline module scopes within one file, or analyze arbitrary expressions, macro expansion, multiline import syntax, or Rust-dialect code. It recognizes only the declaration forms listed above; an accepted language form outside that subset is not covered until the checker is extended.