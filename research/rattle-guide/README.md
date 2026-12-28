<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->
# Rattle source guide

[Ukrainian version](README.uk.md)

This guide records an owner-authored inspection of the Rattle compiler source in <https://github.com/juv4uk/anu-rattle/tree/964c98a009c6a0d360878e6400a96a7dd45be063> at commit `964c98a009c6a0d360878e6400a96a7dd45be063`.

The inspected code is Copyright 2026 Anthropic PBC and is primarily Apache-2.0. Some frontend and library files are links into third-party source trees and retain their own licenses. Check the license of each file before copying it; see `rattle/NOTICE` and the notices next to the source.

| Chapter | Subject |
|---|---|
| [01. Frontend](01-frontend.md) | Syntax, name resolution, types, and traits |
| [02. Compiler pipeline](02-pipeline.md) | From the CLI through MIR and borrow checking |
| [03. Backend](03-backend.md) | From MIR to native executable code |
| [04. Proofs and trust](04-proofs-and-trust.md) | Contracts, the proof checker, and self-hosting |
| [05. Standard library](05-standard-library.md) | Library crates, examples, and their guarantees |

## Evidence limits

This is a source and documentation review. Nothing was built or run, and no proofs were checked. The upstream compiler is large; only the files listed in each chapter were read. Each chapter records what was inspected and what was not. Suggestions for Anu are hypotheses, not verified implementation proposals.
