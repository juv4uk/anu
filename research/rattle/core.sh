#!/usr/bin/env bash
# Зібрати й запустити програму ядра: спершу перевірник ядра, потім компілятор Checked.
HERE=$(cd "$(dirname "$0")" && pwd)
[ "${1:-}" = --opys ] && exec python3 -I "$HERE/core_check.py" --opys
[ $# -ge 1 ] && [ -f "$1" ] || { echo "виклик: core.sh програма.rt [аргументи...]   або   core.sh --opys (опис мови)" >&2; exit 2; }
python3 -I "$HERE/core_check.py" "$1" || exit 1
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
NAME=$(basename "$1")
# модуль systema дописується в кінець, тож номери рядків програми не зсуваються
cat "$1" "$HERE/systema.rt" > "$T/$NAME"; shift
if ! CHECKED_OUT="$T/main" bash "$HERE/checked.sh" "$T/$NAME" 2>"$T/log"; then
  sed "s#$T/##g" "$T/log" >&2
  grep -q "can't be dropped" "$T/log" && echo "підказка: допиши перед struct #[derive(Drop)] або #[derive(Clone, Copy, Drop)]" >&2
  grep -q "moved" "$T/log" && echo "підказка: значення вже передане; передавай &x або додай #[derive(Clone, Copy, Drop)]" >&2
  exit 1
fi
# вичерпаний стек компілятор зупиняє мовчки (SIGTRAP, код 133): пояснюємо самі
{ "$T/main" "$@" 2>&3 3>&-; code=$?; } 3>&2 2>/dev/null
[ $code -eq 133 ] && echo "panicked: стек вичерпано (надто глибока рекурсія або завеликий масив)" >&2
exit $code
