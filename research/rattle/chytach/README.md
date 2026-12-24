<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Слабкий читач: дослід про назви

Пункт 5 [ADR-007](../../../docs/decisions/2026-12-23-rattle-core-subset.md): мова
сама розповідає про себе агентові. Перша перевірка - назви. Мала модель бачить
лише назву й типи функції та складає іспит із відомими відповідями
([ispyt.py](ispyt.py)). Якщо назву зрозуміла слабка модель, сильна майже напевно
теж зрозуміє; зворотне не випливає.

Запуск - [slabkyi-chytach.yml](../../../.github/workflows/slabkyi-chytach.yml) на
раннері GitHub. Моделі завантажуються там і в репозиторій не копіюються, їхні
ліцензії - у [THIRD-PARTY-NOTICES](../../../docs/THIRD-PARTY-NOTICES.md).
