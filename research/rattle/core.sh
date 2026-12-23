#!/usr/bin/env bash
# Зібрати й запустити програму ядра: спершу перевірник ядра, потім компілятор Checked.
HERE=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 1 ] && [ -f "$1" ] || { echo "виклик: core.sh програма.rt [аргументи...]" >&2; exit 2; }
python3 -I "$HERE/core_check.py" "$1" || exit 1
exec bash "$HERE/checked.sh" "$@"
