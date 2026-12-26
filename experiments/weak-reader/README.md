<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Weak-reader experiment

[Ukrainian version](README.uk.md)

This historical study asks whether small language models can infer a function's
behavior from its name and type alone. It is linked to point 5 of
[ADR-007](../../docs/decisions/2026-12-23-rattle-core-subset.md). Its Python
evaluators and workflows have been removed; the results below are not rerun by
the current CI.

## Main findings

In the first test, two small models rated descriptive English names such as `read_stdin` and `write_stdout` substantially higher than transliterated names. The names alone did not reliably communicate that a conversion stops the program when a value does not fit.

In a follow-up test, adding the word `panic` raised the score for `u32_or_panic` from 0.30 to 0.69 for the tested larger models. The project's small vocabulary-based reader performed inconsistently and did not reliably understand unseen transliterations.

A later imitation experiment trained a small model to approximate a larger model's judgments. It reached 90% accuracy on its generated test set, but a simple word-count baseline reached 91%, and the student agreed with the teacher on only 80% of cases.

**Conclusion:** API names can help, but names alone do not explain behavior reliably. Clear compiler diagnostics and language documentation remain necessary. Results are limited to the tested models, small question sets, and scoring method.
