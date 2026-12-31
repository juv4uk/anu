#!/bin/sh
# Programs by chance: the pipeline that pipe.anu makes of each must say what Anu says, up to the question
# where Anu stops. The largest circuits are left out: the simulator needs minutes for them.
# Usage: sh chance.sh FOLDER FIRST LAST [LARGEST]     ANU is the compiler (default: anu). Needs Icarus Verilog.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
anu=${ANU:-anu}
mkdir -p "$1"
for name in pipe chance; do [ -s "$1/$name.exe" ] || "$anu" build "$here/$name.anu" "$1/$name.exe"; done
cd "$1"
n=$2
while [ "$n" -le "$3" ]; do
    ./chance.exe "$n" > "c$n.anu"
    "$anu" build "c$n.anu" "c$n.exe" > /dev/null
    { "./c$n.exe" 2> /dev/null || true; } | tr -d '\r' | grep '^0' > "c$n.expected" || true
    ./pipe.exe < "c$n.anu" > "c$n.sv" || { echo "$n: refused"; head -n 3 "c$n.sv"; exit 1; }
    if [ "$(wc -c < "c$n.sv")" -gt "${4:-150000}" ]; then
        echo "$n: left out, too large"
    else
        for lazy in 0 1; do
            iverilog -g2012 -P tb.LAZY=$lazy -s tb -o "c$n.vvp" "c$n.sv" "$here/tb-chance.sv"
            vvp "c$n.vvp" | awk '/^1/ { exit } /^0/ { print }' > "c$n.circuit"
            cmp "c$n.expected" "c$n.circuit" || { echo "$n: DIFFERENT"; exit 1; }
        done
        echo "$n: the same, $(wc -l < "c$n.expected") answers, $(head -n 1 "c$n.sv" | sed 's/.*anu: //')"
    fi
    n=$((n + 1))
done
