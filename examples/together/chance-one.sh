#!/bin/sh
# Programs by chance: the circuit that verilog.anu makes of each must say for 64 inputs what Anu says, and stop
# on the same ones.
# Usage: sh chance-one.sh FOLDER FIRST LAST     ANU is the compiler (default: anu). Needs Icarus Verilog.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
anu=${ANU:-anu}
mkdir -p "$1"
[ -s "$1/verilog.exe" ] || "$anu" build "$here/verilog.anu" "$1/verilog.exe" > /dev/null
[ -s "$1/chance-one.exe" ] || "$anu" build "$here/chance-one.anu" "$1/chance-one.exe" > /dev/null
cd "$1"
n=$2
while [ "$n" -le "$3" ]; do
    ./chance-one.exe "$n" > "o$n.anu"
    "$anu" build "o$n.anu" "o$n.exe" > /dev/null
    # Where Anu stops, the program is asked again from the next input on.
    : > "o$n.expected"
    lines=0
    while [ "$lines" -lt 64 ]; do
        { "./o$n.exe" "$lines" 2> /dev/null || true; } | tr -d '\r' | grep '^0' >> "o$n.expected" || true
        [ "$(wc -l < "o$n.expected")" -ge 64 ] || echo "1 0" >> "o$n.expected"
        lines=$(wc -l < "o$n.expected")
    done
    ./verilog.exe < "o$n.anu" > "o$n.sv" || { echo "$n: refused"; head -n 3 "o$n.sv"; exit 1; }
    iverilog -g2012 -s tb -o "o$n.vvp" "o$n.sv" "$here/tb.sv"
    vvp "o$n.vvp" 2> "o$n.clocks" | grep -E '^[01] [0-9]+$' > "o$n.circuit"
    cmp "o$n.expected" "o$n.circuit" || { echo "$n: DIFFERENT"; exit 1; }
    echo "$n: the same, $(grep -c '^1' "o$n.expected" || true) stops, $(grep -c 'reg \[31:0\] left' "o$n.sv" || true) dividers, $(cat "o$n.clocks")"
    n=$((n + 1))
done
