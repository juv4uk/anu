#!/bin/sh
# The processor and the card compute work.anu, the circuit made from it is simulated, and the lines
# must be the same. The same for stops.anu, where the circuit must stop where Anu would, and for calls.anu.
# Usage: sh run.sh FOLDER     ANU is the compiler (default: anu). Needs Icarus Verilog.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$1
anu=${ANU:-anu}
mkdir -p "$work"
"$anu" build "$here/verilog.anu" "$work/verilog.exe"
for name in work stops calls; do
    "$anu" run "$here/$name.anu" | tr -d '\r' > "$work/$name.expected"
    "$work/verilog.exe" < "$here/$name.anu" > "$work/$name.sv"
    iverilog -g2012 -o "$work/$name.vvp" -s tb "$work/$name.sv" "$here/tb.sv"
    vvp "$work/$name.vvp" | grep -E '^[01] [0-9]+$' > "$work/$name.circuit"
    cmp "$work/$name.expected" "$work/$name.circuit"
    echo "$name: $(wc -l < "$work/$name.circuit") lines, the same"
    # Eight of them behind one queue: the answers, put back by their tags, are the same.
    iverilog -g2012 -o "$work/$name-farm.vvp" -s tb "$work/$name.sv" "$here/farm.sv" "$here/tb-farm.sv"
    vvp "$work/$name-farm.vvp" | grep -E '^[01] [0-9]+$' > "$work/$name.farm"
    cmp "$work/$name.expected" "$work/$name.farm"
    echo "$name, eight side by side: the same"
done
