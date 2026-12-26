# Anu compiler self-hosting record — 25 December 2026

[Ukrainian version](SELF-HOSTING.uk.md)

On 25 December 2026, the Anu compiler, written in Anu, compiled its own source into a Linux x86-64 executable. That executable compiled the same source again and produced the same output byte for byte.

## Reproduction sequence

1. `rustc` compiled `language/compiler.anu` as the bootstrap generation.
2. The bootstrap compiler compiled `language/compiler.anu` into the first native generation.
3. The first native generation compiled the source again.
4. The two native outputs were identical.

The recorded source commit was `4b852cad47e8f424e364a31af853868117e1f0b8`. The source then had 1,886 lines and 52,938 bytes. Both native generations were 58,136 bytes, with SHA-256 `efac1a88449743e28325b16c36b063e92403a2f20f79740f6194b3720e1923dd`.

The run was reproduced on Windows 11 with WSL (Kali Linux), using `rustc 1.101.0`. The same commit also passed the self-build step on GitHub Actions, with both the Rust and Rattle bootstrap routes.

Run the complete checks from the repository root with:

```powershell
python run_tests.py
```

The suite checks that the generations match. This demonstrates self-reproduction, not compiler correctness. Differential tests compare selected compiler behavior with `rustc`; the compiler is not formally proved. See [Anu guarantees](GUARANTEES.md).
