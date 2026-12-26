# Repository language policy

English is the canonical language of this repository's files, paths, source comments, tooling identifiers, technical communication, and primary documentation. Anu is designed first for AI agents: consistent, direct English helps even small and less capable models understand the project and produce correct Anu code.

## Documentation files

- Keep the canonical document in an English-named file, normally `NAME.md`.
- Put the complete Ukrainian version in a separate sibling file, normally `NAME.uk.md`.
- Do not mix English and Ukrainian sections in the same canonical document.
- Do not use Ukrainian words in Latin transliteration in canonical English prose. Use an English term or put Ukrainian text in the `.uk.md` counterpart. Keep literal syntax and identifiers in code spans or code blocks.
- Keep the pair semantically aligned. English is authoritative if a mismatch is found; correct the Ukrainian counterpart.

## Source and project files

- Use clear English names for files, directories, modules, symbols, and generated artifact names. Do not use Ukrainian transliteration as a substitute for English names.
- Write source-code comments, doc comments, test descriptions, diagnostic text, commit messages, issue titles/bodies, and pull-request text in English.
- English is the default language for CLI help, diagnostics, and tool output. Ukrainian localization is opt-in only where explicitly supported (for example, `CORE_LANG=uk`); it must not replace the English default.
- Write GitHub issue and pull-request titles and descriptions in English. Keep quoted code, logs, and test payloads unchanged; reviewers must distinguish prose from literal examples.
- Keep the language syntax separate from repository communication. Do not change Anu keywords, syntax, or source alphabet unless the owner explicitly approves that language-design change.
- Ukrainian text is allowed in Ukrainian documentation counterparts (`.uk.md`) and deliberate test fixtures whose purpose is to test Unicode, localization, or Ukrainian text. Such fixture content must not become an accidental source-comment or filename convention.

## Scope and migration

This policy applies to maintained Anu files at the repository root and to Anu's `docs/`, `.github/`, scripts, examples, tests, and build configuration. It is not automatically enforced by a language-policy checker in CI; reviewers must apply it manually. The former CML project is isolated under `cml/`; its preserved source tree and archived workflows are separate from Anu's active source and build surface. Keep the two projects separate. Third-party vendored material, upstream submodules, generated snapshots, binary fixtures, and historical records must not be rewritten blindly; preserve provenance and handle necessary migration explicitly.

The existing tree contains older transliterated names and mixed-language documents. Track their cleanup as explicit migration work; do not rename or rewrite files mechanically without updating references and validating the result.

See [the Ukrainian version](LANGUAGE-POLICY.uk.md).
