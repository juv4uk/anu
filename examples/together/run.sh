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
    # The answers taken only now and then: none is lost.
    iverilog -g2012 -P tb.LAZY=1 -o "$work/$name-lazy.vvp" -s tb "$work/$name.sv" "$here/farm.sv" "$here/tb-farm.sv"
    vvp "$work/$name-lazy.vvp" | grep -E '^[01] [0-9]+$' > "$work/$name.lazy"
    cmp "$work/$name.expected" "$work/$name.lazy"
done
# A pipeline: an input every clock.
"$anu" build "$here/pipe.anu" "$work/pipe.exe"
for name in stops dark; do
    "$anu" run "$here/$name.anu" | tr -d '\r' > "$work/$name.expected"
    "$work/pipe.exe" < "$here/$name.anu" > "$work/$name-pipe.sv"
    for lazy in 0 1; do
        iverilog -g2012 -DPIPE -P tb.LAZY=$lazy -o "$work/$name-pipe.vvp" -s tb "$work/$name-pipe.sv" "$here/tb-farm.sv"
        vvp "$work/$name-pipe.vvp" | grep -E '^[01] [0-9]+$' > "$work/$name.pipe"
        cmp "$work/$name.expected" "$work/$name.pipe"
    done
    echo "$name, a pipeline: the same"
done
# Loops, arrays, memory between the questions: programs by chance.
sh "$here/chance.sh" "$work/chance" 1 24
# One question at a time, many divisions: programs by chance.
sh "$here/chance-one.sh" "$work/chance-one" 1 12
# A program as bits: the same circuit from them as from its text.
sh "$here/bits/run.sh" "$work/bits"
