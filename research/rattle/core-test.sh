#!/usr/bin/env bash
# Кожна конструкція ядра має зібратися компілятором Checked і надрукувати очікуване.
cd "$(dirname "$0")/core" || exit 1
bad=0
while IFS='|' read -r f want; do
  got=$(bash ../checked.sh "$f" 2>/tmp/core.log)
  if [ "$got" = "$want" ]; then echo "так  $f: $got"; else echo "НІ   $f: '$got', чекали '$want'"; grep -m3 -E 'error' /tmp/core.log; bad=1; fi
done <<'T'
01-zminni.rt|13 true
02-protsedury.rt|50
03-keruvannia.rt|120 5
04-zapysy.rt|6 2
05-masyvy.rt|42
06-moduli.rt|42
07-protsedurnyi-parametr.rt|42
T
exit $bad
