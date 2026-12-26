# Experiments

[Ukrainian version](README.uk.md)

This directory groups historical experiment records. Their Python runners have
been removed; the recorded results are not reproduced by the compiler's Rust
package or its ordinary language test corpus.

- `agent-evaluation/` records attempts by AI agents to write programs from the language description.
- `weak-reader/` studies whether small language models can infer API behavior from function names.
- `small-model/` measures how small local models perform when writing Anu programs.
- `exhaustive-checking/` demonstrates checking every input in finite domains without an external theorem prover.
- `sens-d3-placement/` compares an Anu implementation of the SENS D3 placement task with its reference.
- `sens-function-placement/` compares an Anu implementation of the SENS function-placement task with its reference.

These are focused experiments and evidence records. Their results do not automatically establish general language guarantees or correctness of the compiler.
