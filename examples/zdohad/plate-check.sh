#!/bin/sh
# The exam of plate.anu: a made plate of 1500 x 1500 points where the answers are known. 150 stars in three exposures,
# 60 grains of dust of a wrong shape and 30 flashes that look like a star but are there once.
# Usage: sh plate-check.sh PLATE_PROGRAM [SEED]      needs perl and awk
set -eu
program=$1; seed=${2:-1}
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
perl -e '
    use strict; my ($seed, $truth) = @ARGV; srand($seed); my $w = 1500; my @p; my @taken;
    for (0 .. $w * $w - 1) { $p[$_] = 150 + 2.5 * (rand() + rand() + rand() + rand() - 2) * 1.73; }
    # One dot: a bell of light, sharp x and sharp y in points.
    sub dot { my ($x, $y, $deep, $a, $b) = @_;
        for my $v (int($y) - 9 .. int($y) + 9) { for my $u (int($x) - 9 .. int($x) + 9) {
            $p[$v * $w + $u] -= $deep * exp(-(($u - $x) ** 2 / $a ** 2 + ($v - $y) ** 2 / $b ** 2) / 2); } } }
    # A place where nothing stands yet.
    sub spot { while (1) { my ($x, $y) = (80 + rand(1340), 80 + rand(1340)); my $free = 1;
        for (@taken) { $free = 0 if abs($$_[0] - $x) < 30 && abs($$_[1] - $y) < 60; } if ($free) { push @taken, [$x, $y]; return ($x, $y); } } }
    open my $t, ">", $truth or die;
    for (1 .. 150) { my ($x, $y) = spot(); my $d = 30 + rand(70); dot($x + $_ * -1, $y + $_ * 15, $d, 1.3, 1.3) for 0 .. 2; }
    for (1 .. 60) { my ($x, $y) = spot(); my $wide = 2.6 + rand(1); my @s = rand() < 0.5 ? ($wide, 1.1) : (0.7, 0.7 + rand(0.2)); dot($x, $y, 40 + rand(60), @s); printf $t "dust %d %d\n", $x, $y; }
    for (1 .. 30) { my ($x, $y) = spot(); dot($x, $y, 40 + rand(60), 1.3, 1.3); printf $t "flash %d %d\n", $x, $y; }
    binmode STDOUT; print pack "C*", map { my $v = int($_ + 0.5); $v < 0 ? 0 : $v > 255 ? 255 : $v } @p;
' "$seed" "$work/truth" > "$work/plate"
"$program" 1500 20 1480 20 1480 3 < "$work/plate" > "$work/said"
grep -v '^sight' "$work/said"
awk 'FNR == NR { if ($2 == "alone") { n++; x[n] = $4 / 100; y[n] = $6 / 100 } next }
     { all[$1]++; for (i = 1; i <= n; i++) if ((x[i] - $2) ^ 2 + (y[i] - $3) ^ 2 < 16) { met[$1]++; break } }
     END { printf "flashes %d, found %d; dust %d, taken for a star %d; other %d\n", all["flash"], met["flash"], all["dust"], met["dust"], n - met["flash"] - met["dust"]
           exit !(met["flash"] >= 20 && met["dust"] <= 6 && n - met["flash"] - met["dust"] <= 3) }' "$work/said" "$work/truth" && echo ok
