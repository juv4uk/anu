#!/usr/bin/env bash
# Кожна конструкція ядра має зібратися компілятором Checked і надрукувати очікуване.
cd "$(dirname "$0")/core" || exit 1
bad=0
while IFS='|' read -r f want; do
  got=$(bash ../core.sh "$f" 2>/tmp/core.log)
  if [ "$got" = "$want" ]; then echo "так  $f: $got"; else echo "НІ   $f: '$got', чекали '$want'"; grep -m3 -E 'error' /tmp/core.log; bad=1; fi
done <<'T'
01-zminni.rt|13 true 5000000003
02-protsedury.rt|50
03-keruvannia.rt|120 5
04-zapysy.rt|6 2
05-masyvy.rt|42
06-moduli.rt|42
07-protsedurnyi-parametr.rt|42
T
got=$(bash ../core.sh 08-chytach.rt < 08-chytach.rt 2>/tmp/core.log)
case $got in "дужки в порядку"*) echo "так  08-chytach.rt (сам себе): $got";; *) echo "НІ   08-chytach.rt: '$got'"; bad=1;; esac
got=$(echo "3 10 7" | bash ../core.sh 10-stek-i-chysla.rt 2>/tmp/core.log | tr "\n" " ")
[ "$got" = "7 10 3 " ] && echo "так  10-stek-i-chysla.rt: $got" || { echo "НІ   10-stek-i-chysla.rt: '$got'"; bad=1; }
head -c 70000 /dev/zero | bash ../core.sh 08-chytach.rt >/tmp/big.out 2>&1; c=$?
if [ $c -ne 0 ]; then echo "так  завеликий ввід зупиняє програму, код $c"; else echo "НІ   завеликий ввід прийнято"; bad=1; fi
W=$(mktemp -d); cat 09-perevirnyk.rt ../systema.rt > $W/p.rt
if CHECKED_OUT=$W/p.bin bash ../checked.sh $W/p.rt 2>/tmp/core.log && python3 -I ../zvirka.py $W/p.bin 3000 ${SEED:-2026}; then echo "так  09-perevirnyk.rt збігається з еталоном"; else echo "НІ   09-perevirnyk.rt"; bad=1; fi
rm -rf $W
opys=$(python3 -I ../core_check.py --opys)
if [ "$(printf '%s\n' "$opys" | grep -c '^### 0')" = 8 ] && printf '%s' "$opys" | grep -q '^program  = '; then echo "так  --opys: граматика й 9 прикладів"; else echo "НІ   --opys"; bad=1; fi
D=$(mktemp -d); printf '#![dialect(Checked)]\nstruct S { a: u32 }\nfn main() {\n    let s = S { a: 1 };\n    println!("{}", s.a);\n}\n' > $D/bez-drop.rt
if ! bash ../core.sh $D/bez-drop.rt >/tmp/drop.log 2>&1 && grep -q '^підказка: допиши перед struct' /tmp/drop.log; then echo "так  запис без Drop: відмова з підказкою"; else echo "НІ   запис без Drop"; cat /tmp/drop.log; bad=1; fi
rm -rf $D
for f in zaboroneno/*.rt; do
  if why=$(python3 -I ../core_check.py "$f" 2>&1); then echo "НІ   $f: прийнято, а мало відхилитись"; bad=1; else echo "так  $f: $why"; fi
done
exit $bad
