<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Small-model evaluation

[Ukrainian version](README.uk.md)

This experiment measures whether small local code models can write Anu programs. The benchmark contains 20 input/output tasks, one attempt per task, and checks the generated code with the Anu checker, compiler, and output comparison.

| Model | Plain Rust | Anu with short guide | Anu with full description |
|---|---:|---:|---:|
| Qwen2.5-Coder-0.5B-Instruct | 2/20 | 0/20 | 1/20 |
| Qwen2.5-Coder-1.5B-Instruct | 3/20 | 1/20 | 1/20 |

The models often ignored unsupported-syntax rules. The larger model also struggled with ordinary Rust: 11 of 20 programs did not compile, and six more printed answers in prose rather than the required format. The full Anu description exceeded the 4 GB GPU memory and used system memory.

**Conclusion:** the tested models did not reach the project's threshold for fine-tuning. The evidence is limited to two models, one attempt per task, and twenty tasks; it is not a general measure of model capability.

## Machine-readable report

The optional JSON report uses stable English values:

- `mode`: `rust`, `concise`, or `full`.
- `verdict`: `accepted`, `unsafe`, `language`, `compiler`, `runtime_stop`, or `output`.

These values are part of the report format and are not localized. Run `python3 experiments/small-model/evaluate.py --judge` to test the judge against known solutions without downloading model weights or using CUDA; the check requires `rustc`.
