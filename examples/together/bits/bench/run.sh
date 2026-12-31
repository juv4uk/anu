#!/bin/sh
# Reads one program in four forms and prints for each the median, the least and the most time in nanoseconds
# and an answer, which must be the same: text, bits, whole bytes, trits.
# Usage: sh run.sh FOLDER PROGRAM.anu [TIMES]     ANU is the compiler (default: anu).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
program=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
times=${3:-3}
anu=${ANU:-anu}
mkdir -p "$1/text" "$1/bits" "$1/bytes" "$1/trits"
cd "$1"
cp "$here/bench.anu" text/; cp "$here/../../source.anu" text/
for form in bits bytes trits; do
    cp "$here/../signs.anu" "$form/"
    sed 's/^mod source;/mod signs;\nmod source;/' "$here/bench.anu" > "$form/bench.anu"
    if [ $form = bits ]; then
        cp "$here/../bitsource.anu" bits/source.anu
    else
        awk -v part="$here/cut-$form.anu.part" '/^pub fn cut\(/ { while ((getline line < part) > 0) print line; skip = 1 }
            !skip { print } skip && /^}/ { skip = 0 }' "$here/../bitsource.anu" > "$form/source.anu"
    fi
done
for form in text bits bytes trits; do "$anu" build "$form/bench.anu" "$form.exe"; done
cp "$here/../signs.anu" "$here/to-bytes.anu" "$here/to-trits.anu" .
"$anu" build "$here/../bits.anu" pack.exe
"$anu" build to-bytes.anu to-bytes.exe
"$anu" build to-trits.anu to-trits.exe
tr -d '\r' < "$program" > in.text
{ tr -d '\r' < "$here/../words"; echo; cat in.text; } | ./pack.exe b > in.bits
./to-bytes.exe < in.bits > in.bytes
./to-trits.exe < in.bits > in.trits
wc -c in.text in.bits in.bytes in.trits
i=0
while [ $i -lt "$times" ]; do
    for form in text bits bytes trits; do "./$form.exe" < "in.$form" | tr -d '\r' | paste - - | sed "s/^/$form /"; done
    i=$((i + 1))
done | sort
