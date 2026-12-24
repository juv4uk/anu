# Third-party dependencies

This repository's author-owned work is released under [ВОЛЬНОСТІ](../LICENSE).
Cargo dependencies retain their own upstream licenses; no dependency source is
copied into this repository.

| Dependency | Version policy | License | Purpose | Source |
|---|---:|---|---|---|
| `wgpu` | `30.0.0` | MIT OR Apache-2.0 | Optional `gpu-wgpu` device/runtime backend | <https://crates.io/crates/wgpu/30.0.0> |
| `pollster` | `1.0.1` | MIT OR Apache-2.0 | Blocking native entry point for the optional runtime | <https://crates.io/crates/pollster/1.0.1> |
| `cudarc` | `0.19.9` | MIT OR Apache-2.0 | Optional CUDA Driver and NVRTC runtime backend | <https://crates.io/crates/cudarc/0.19.9> |
| `Qwen/Qwen2.5-0.5B-Instruct` | `7ae557604adf` | Apache-2.0 | "Weak reader" naming experiment; downloaded in CI only | <https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct> |
| `HuggingFaceTB/SmolLM2-1.7B-Instruct` | `31b70e2e869a` | Apache-2.0 | "Weak reader" naming experiment; downloaded in CI only | <https://huggingface.co/HuggingFaceTB/SmolLM2-1.7B-Instruct> |
| `Qwen/Qwen2.5-Coder-0.5B-Instruct` | `ea3f2471cf1b` | Apache-2.0 | Local model exam `research/rattle/nn`; kept outside the repository | <https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct> |
| `Qwen/Qwen2.5-Coder-1.5B-Instruct` | `2e1fd397ee46` | Apache-2.0 | Local model exam `research/rattle/nn`; kept outside the repository | <https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct> |

These dependencies remain governed by the upstream licenses shown above. Their
presence does not replace or redefine the repository's author license.

---

# Сторонні залежності (Ukrainian)

Авторська робота цього репозиторію поширюється під [ВОЛЬНОСТЯМИ](../LICENSE).
Залежності Cargo зберігають власні upstream-ліцензії; вихідний код жодної із
залежностей не копіюється до цього репозиторію.

| Залежність | Політика версій | Ліцензія | Призначення | Джерело |
|---|---:|---|---|---|
| `wgpu` | `30.0.0` | MIT OR Apache-2.0 | Опціональний `gpu-wgpu` пристрій/середовище виконання | <https://crates.io/crates/wgpu/30.0.0> |
| `pollster` | `1.0.1` | MIT OR Apache-2.0 | Синхронна точка входу для опціонального середовища виконання | <https://crates.io/crates/pollster/1.0.1> |
| `cudarc` | `0.19.9` | MIT OR Apache-2.0 | Опціональний бекенд для виконання через CUDA Driver та NVRTC | <https://crates.io/crates/cudarc/0.19.9> |
| `Qwen/Qwen2.5-0.5B-Instruct` | `7ae557604adf` | Apache-2.0 | Дослід «слабкий читач»; завантажується лише в CI | <https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct> |
| `HuggingFaceTB/SmolLM2-1.7B-Instruct` | `31b70e2e869a` | Apache-2.0 | Дослід «слабкий читач»; завантажується лише в CI | <https://huggingface.co/HuggingFaceTB/SmolLM2-1.7B-Instruct> |
| `Qwen/Qwen2.5-Coder-0.5B-Instruct` | `ea3f2471cf1b` | Apache-2.0 | Локальний іспит `research/rattle/nn`; лежить поза репозиторієм | <https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct> |
| `Qwen/Qwen2.5-Coder-1.5B-Instruct` | `2e1fd397ee46` | Apache-2.0 | Локальний іспит `research/rattle/nn`; лежить поза репозиторієм | <https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct> |

Ці залежності й надалі регулюються зазначеними upstream-ліцензіями. Їхня
наявність не замінює і не перевизначає авторську ліцензію репозиторію.


Повна обов'язкова політика для агентів: [Політика ВОЛЬНОСТЕЙ](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md). Вона пояснює межу авторської роботи, upstream-компонентів і процедуру перевірки provenance.

## Ліцензія авторської роботи та межі

Підтверджені оригінальні авторські матеріали CML поширюються під кореневим [LICENSE](../LICENSE), який містить канонічний текст ВОЛЬНОСТЕЙ. Cargo-залежності зберігають власні upstream-ліцензії та copyright/NOTICE. Не застосовуй кореневий LICENSE до залежностей і не замінюй їхні умови.

Повні правила агентам, переваги, правові межі та provenance: [LICENSING-POLICY.md](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md).
