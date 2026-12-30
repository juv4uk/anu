#!/bin/sh
# One program, ../../zdohad/eye.anu, as bits. Checks that
#   the text comes back byte for byte from its bits, its names and its view;
#   the same program without comments and lines, and in Ukrainian, has the same bits, and a changed one has not;
#   pipe.anu makes the same circuit, byte for byte, from the bits as from the text.
# Usage: sh run.sh FOLDER     ANU is the compiler (default: anu).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$1
anu=${ANU:-anu}
mkdir -p "$work/pipe"
cd "$work"
"$anu" build "$here/bits.anu" bits.exe
"$anu" build "$here/../pipe.anu" text-pipe.exe
cp "$here/signs.anu" pipe/signs.anu
cp "$here/bitsource.anu" pipe/source.anu
sed 's/^mod source;/mod signs;\nmod source;/' "$here/../pipe.anu" > pipe/pipe.anu
"$anu" build pipe/pipe.anu bits-pipe.exe
for language in en uk; do { tr -d '\r' < "$here/words.$language"; echo; } > "$language.words"; done
tr -d '\r' < "$here/../../zdohad/eye.anu" > eye.anu
tr -d '\r' < "$here/eye.uk" > eye.uk
cat en.words eye.anu > in
./bits.exe b < in > eye.bits
./bits.exe n < in > eye.names
./bits.exe v < in > eye.view
cat en.words eye.bits eye.names eye.view | ./bits.exe s > back.anu
cmp back.anu eye.anu
echo "text $(wc -c < eye.anu) bytes, bits $(wc -c < eye.bits), names $(wc -c < eye.names), view $(wc -c < eye.view); the same text again"
cat uk.words eye.bits eye.uk eye.view | ./bits.exe s > eye-uk.anu
cat uk.words eye-uk.anu | ./bits.exe b | cmp - eye.bits
sed 's://.*::; s/^ *//' eye.anu | tr '\n' ' ' | cat en.words - | ./bits.exe b | cmp - eye.bits
echo "in Ukrainian, and in one line without comments: the same bits"
sed 's/shown \* weight/shown * shown/' eye.anu | cat en.words - | ./bits.exe b > other.bits
if cmp -s other.bits eye.bits; then echo "a changed program has the same bits"; exit 1; fi
./text-pipe.exe < eye.anu > text.sv
cat eye.bits eye.names | ./bits-pipe.exe > bits.sv
cmp text.sv bits.sv
echo "circuit of $(wc -l < bits.sv) lines from the bits: the same as from the text"
# Without the names too: only the ports are called n0, n1, n2.
./bits-pipe.exe < eye.bits > nameless.sv
test "$(wc -l < nameless.sv)" = "$(wc -l < text.sv)"
