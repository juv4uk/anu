#!/usr/bin/env bash
# Verify claimed Rattle features by running programs. Linux x86-64 only (use WSL on Windows).
# Usage: verify-rattle.sh [path-to-juv4uk/rattle]
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/.." && pwd)
FORK=${1:-$ROOT/../../rattle}
ART=$ROOT/../../sens/compiler/external/rattle
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
(cd "$ART" && sha256sum -c SHA256SUMS) || exit 1
cp "$ART/rattle" "$T/rattle.bin" && chmod +x "$T/rattle.bin"
git -C "$FORK" archive c735baaf8030a3118e87fad207e5935c9be24013 rattle/library | tar -x -C "$T" || exit 1
R=$T/rattle.bin; L=$T/rattle/library; W=$T/w; mkdir -p "$W/out"; cd "$W"
LIBS="core=$L/core/src/lib.rt os=$L/os/src/lib.rt,core access=$L/access/src/lib.rt,core,os heap=$L/heap/src/lib.rt,core,access,os global=$L/global/src/lib.rt,core alloc=$L/alloc/src/lib.rt,core,global std=$L/std/src/lib.rt,core,access,alloc,global,heap,os"
ALL=core,os,access,heap,global,alloc,std
b() { n=$1; shift; rm -f "out/$n"; $R build --unproved "$@" --crate-name "$n" --output "out/$n" --library-crates $ALL $LIBS "$n=$W/$n.rt,core,std" >log 2>&1; }
t() { n=$1; shift; cat > "$n.rt"; if b "$n" "$@"; then "./out/$n" >res 2>&1; c=$?; echo "$n $*: built, exit code $c: $(head -2 res | tr '\n' ' ' | sed "s#$W/##g" | cut -c1-120)"; else echo "$n $*: BUILD FAILED: $(grep -m1 '^error' log)"; fi; }

echo "== 1. memory errors (expected to fail at build time)"
echo 'fn r() -> &'"'"'static u32 { let x = 5; &x } fn main() { println!("{}", r()); }' | t dangling
echo 'fn main() { let mut x = 1; let a = &mut x; let b = &mut x; *a += 1; *b += 1; println!("{x}"); }' | t two_mut
echo 'fn main() { let v = vec![1u32, 2]; let w = v; println!("{} {}", v.len(), w.len()); }' | t use_after_move
echo 'fn main() { let mut v = vec![1u32]; let first = &v[0]; v.push(2); println!("{first}"); }' | t grow_while_borrowed
echo 'fn main() { let mut n = 0u32; std::thread::scope(|s| { s.spawn(|| n += 1); s.spawn(|| n += 1); }); println!("{n}"); }' | t data_race

for d in "" '#![dialect(Rust)]'; do
  echo "== 2. runtime checks without proofs, ${d:-native dialect}"
  for o in "" -O3; do
    printf '%s\nfn main() { let secret = [7777u32; 1]; let a = [1u32, 2, 3]; let i = std::hint::black_box(3usize); println!("out of bounds: {} {}", a[i], secret[0]); }\n' "$d" | t oob_read $o
    printf '%s\nfn main() { let mut v = vec![1u32, 2, 3]; let w = vec![5u32, 5, 5]; let mut i = 3usize; while i < 12 { v[std::hint::black_box(i)] = 99; i += 1; } println!("neighbor: {:?}", w); }\n' "$d" | t oob_write $o
    printf '%s\nfn main() { let x = std::hint::black_box(255u8); let y = x + 1; println!("{y}"); }\n' "$d" | t overflow $o
  done
done
echo 'fn add_ten(x: u32) -> u32 ensures { result = x } { x + 10 } fn main() { println!("{}", add_ten(1)); }' | t false_contract

echo "== 3. incremental rebuild after a source change"
echo '#![dialect(Rust)]' > inc.rt; echo 'fn main() { println!("version 0"); }' >> inc.rt
coproc C { $R build --unproved --incremental --crate-name inc --output out/inc --library-crates $ALL $LIBS "inc=$W/inc.rt,core,std" 2>&1; }
ok() { while read -r line <&"${C[0]}"; do [ "$line" = ok ] || [ "$line" = failed ] && break; done; }
ms() { echo $((($(date +%s%N) - $1) / 1000000)); }
a=$(date +%s%N); ok; echo "first build: $(ms $a) ms"
for i in 1 2 3 4 5; do printf '#![dialect(Rust)]\nfn main() { println!("version %s"); }\n' $i > inc.rt; a=$(date +%s%N); echo >&"${C[1]}"; ok; echo "change $i: $(ms $a) ms, program output: $(./out/inc)"; done
kill "$C_PID" 2>/dev/null

echo "== 4. sieve to 50,000,000, three passes (average of five runs)"
cat > sieve.c <<'P'
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main(void) { size_t n = 50000000, sum = 0; for (int r = 0; r < 3; r++) { unsigned char *s = malloc(n + 1); memset(s, 1, n + 1); s[0] = s[1] = 0; for (size_t p = 2; p * p <= n; p++) if (s[p]) for (size_t m = p * p; m <= n; m += p) s[m] = 0; for (size_t i = 0; i <= n; i++) sum += s[i]; free(s); } printf("%zu\n", sum); }
P
cat > sieve.rt <<'P'
#![dialect(Rust)]
fn main() { let n: usize = 50_000_000; let mut sum = 0usize; for _ in 0..3 { let mut s = vec![1u8; n + 1]; s[0] = 0; s[1] = 0; let mut p = 2; while p * p <= n { if s[p] == 1 { let mut m = p * p; while m <= n { s[m] = 0; m += p; } } p += 1; } let mut i = 0; while i <= n { sum += s[i] as usize; i += 1; } } println!("{sum}"); }
P
run() { s=0; for i in 1 2 3 4 5; do a=$(date +%s%N); "./$1" >res; s=$((s + $(ms $a))); done; echo "$2: $((s / 5)) ms, result $(cat res)"; }
for o in "" -O3; do b sieve $o && run out/sieve "rattle ${o:-dev}"; done
if command -v gcc >/dev/null; then gcc --version | head -1; for o in -O0 "-O3 -march=native"; do gcc $o sieve.c -o gs && run gs "gcc $o"; done; fi
