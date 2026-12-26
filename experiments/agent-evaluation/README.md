# Agent evaluation

[Ukrainian version](README.uk.md)

This folder preserves a 2026-12-23 study in which an AI agent wrote six small programs using the Anu language description, without examples or access to the compiler.

The agent solved five tasks on the first attempt. A record-shaped maximum-area task required a second attempt after the compiler reported a missing `#[derive(Drop)]` declaration.

**Limitations:** the agent already knew Rust and could fill gaps from that knowledge. The task set was small and each task had one attempt. This does not show that the Anu description alone is sufficient.

The original prompts and generated programs are kept here. Some programs target the language core as it existed before the 2026-12-23 reduction and are intentionally retained as historical evidence; the current checker rejects some of them.
