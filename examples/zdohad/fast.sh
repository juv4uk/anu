#!/bin/sh
# Builds an Anu program of this folder with the optimizing Ratl of this computer. Anu programs are
# Rattle programs too, so the output is the same, byte for byte; next.anu then runs 2 to 3 times faster
# (500 pictures: 19 to 26 s built by Anu on four cores, 9 to 10 s built so on one, on an i5-6400). No proof is checked.
# Usage: sh fast.sh PROGRAM.anu NAME     makes NAME.exe in the current folder. Windows, Git Bash.
# RATL_KIT is the folder with rattle.exe and build.ps1 (the one with -Level).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
source=$1; name=$2
kit=${RATL_KIT:-$HOME/Downloads/rattle-for-windows/rattle-for-windows}
whole=$name.ratl.rt
# The modules it names, of its own folder or of lib.
grep -oE "^mod [a-z_]+;" "$source" | tr -d ";" | while read -r mod module; do
    for from in "$(dirname "$source")" "$here/../../lib"; do
        if [ -f "$from/$module.anu" ]; then tr -d "\r" < "$from/$module.anu" > "$module.rt"; break; fi
    done
done
{
    printf '#![dialect(Rust)]\n#![targets("x86_64-windows")]\n'
    # The one input that system.anu lacks: the bytes of the arguments.
    sed 's/^use system::argument_byte;\r*$/fn argument_byte(which: usize, i: usize) -> u8 {\n    match std::env::args().nth(which + 1) {\n        Some(a) => if i < a.len() { a.as_bytes()[i] } else { 0u8 },\n        None => 0u8,\n    }\n}/' "$source"
    cat "$here/../../language/system.anu"
} | tr -d '\r' > "$whole"
trap 'rm -f "$whole"' EXIT
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$kit/build.ps1")" "$whole" "$name" -Level O3
