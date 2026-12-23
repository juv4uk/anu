#!/usr/bin/env bash
# Зібрати й запустити програму ядра: спершу перевірник ядра, потім компілятор Checked.
HERE=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 1 ] && [ -f "$1" ] || { echo "виклик: core.sh програма.rt [аргументи...]" >&2; exit 2; }
python3 -I "$HERE/core_check.py" "$1" || exit 1
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
NAME=$(basename "$1")
# модуль systema дописується в кінець, тож номери рядків програми не зсуваються
cat "$1" "$HERE/systema.rt" > "$T/$NAME"; shift
bash "$HERE/checked.sh" "$T/$NAME" "$@"
