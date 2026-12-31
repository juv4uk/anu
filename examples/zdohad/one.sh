#!/bin/sh
# The one way into Zdohad: a photograph or a film of the sky goes in, and sentences for a person come out.
#
#   sh one.sh photo PROGRAMS SKY PHOTOGRAPH FOCUS BYTES [TIME]
#       FOCUS and BYTES as in gaze.anu, the photograph has 1152 x 768 points. TIME as 2026-12-30T22:15 in UTC: without it the planets are not known.
#   sh one.sh film PROGRAMS SKY FILM "POLE SCALE TURN STEP DAY"
#       the film has 192 x 192 bytes a picture, the five numbers are the view of a camera that looks straight up, see next.anu and sight.anu
#
#   PROGRAMS  a folder with the programs, each built by "anu build X.anu X.exe": gaze expect names place cloud wander say for a photograph,
#             next streak why wander say for a film, and star too when stars.lines is in SKY
#   SKY       a folder with stars_0_0v0_*.cat and stars_1_0v0_*.cat of Stellarium. The programs keep there what they need again:
#             clouds.lines, asked once from the network (see clouds.sh). A file place.line with a line "stand", see stand.anu, says where the camera stood;
#             it is private and belongs into no repository
#   LINES=FILE in the environment keeps the lines of the parts;  SAY=FILE another language than say-uk.lines;  FAINTEST=5000 as in expect.anu
#
# The way: 1. gaze finds where the camera looked; 2. expect and wander say what must be there; 3. what is not so gets a cause from cloud and
# wander, in a film from why and streak; 4. say tells what is left. The parts and their limits are described in README.md.
set -eu
kind=$1; programs=$2; sky=$3; picture=$4
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
words=${SAY:-$here/say-uk.lines}
stand() { if [ -f "$sky/place.line" ]; then cat "$sky/place.line"; fi; }
finish() { if [ -n "${LINES:-}" ]; then cp "$work/told" "$LINES"; fi; cat "$words" "$work/told" | "$programs/say.exe"; }

if [ "$kind" = film ]; then
    # shellcheck disable=SC2086
    set -- $5
    "$programs/next.exe" 2 120 45 24 "$@" 100000 1 < "$picture" > "$work/raw" & a=$!
    "$programs/next.exe" 1 120 45 0 "$@" 100000 1 < "$picture" > "$work/surprise"
    wait $a
    tr -d '\r' < "$work/raw" > "$work/seen"
    # The surprise begins with the third picture.
    "$programs/streak.exe" 100 < "$work/surprise" | tr -d '\r' | awk '{ $4 += 2; print }' > "$work/streaks"
    { grep '^view' "$work/seen"; stand; { cat "$work/streaks"; grep '^sight' "$work/seen" || true; } | sort -s -k4,4n -k2,2r; } > "$work/lines"
    if [ -f "$sky/stars.lines" ]; then cat "$sky/stars.lines" "$work/lines" | "$programs/star.exe" > "$work/named"; mv "$work/named" "$work/lines"; fi
    "$programs/why.exe" 3 24 1 < "$work/lines" | "$programs/wander.exe" | "$programs/why.exe" 3 24 2 | tr -d '\r' > "$work/told"
    finish
    exit
fi
[ "$kind" = photo ]

focus=$5; bytes=$6; when=${7:-}
cat "$sky"/stars_0_0v0_*.cat "$picture" | "$programs/gaze.exe" "$focus" "$bytes" | tr -d '\r' > "$work/view"
case $(cat "$work/view") in view*) ;; *) cp "$work/view" "$work/told"; finish; exit;; esac
if [ ! -s "$sky/clouds.lines" ]; then sh "$here/clouds.sh" > "$work/clouds" && mv "$work/clouds" "$sky/clouds.lines" || echo "the clusters and nebulae are not known: no network" >&2; fi
[ -f "$sky/clouds.lines" ] || : > "$sky/clouds.lines"
# shellcheck disable=SC2046
cat "$sky"/stars_0_0v0_*.cat "$sky"/stars_1_0v0_*.cat "$picture" | "$programs/expect.exe" 2 "$bytes" "${FAINTEST:-5000}" $(cat "$work/view") |
    cat "$sky/clouds.lines" - | "$programs/cloud.exe" | tr -d '\r' > "$work/found"
# The law comes last, but it is asked for all the bodies, seen or not.
if [ -n "$when" ]; then
    day=$(echo "$when" | awk -F'[-T:Z]' '{ y = $1; m = $2; if (m < 3) { y--; m += 12 } a = int(y / 100)
        printf "%.0f", (int(365.25 * (y + 4716)) + int(30.6001 * (m + 1)) + $3 + 2 - a + int(a / 4) - 1524.5 - 2415020.5) * 100000 + ($4 * 3600 + $5 * 60 + $6) / 0.864 }')
    { stand; echo "sight time day $day"; sed "s/^view.*/& day $day every 0/" "$work/found"; } | "$programs/wander.exe" places | tr -d '\r' | grep -v '^stand\|^sight time' > "$work/law"
    mv "$work/law" "$work/found"
fi
# A light too faint to be judged counts only where the law expects a body.
awk '!/ faint 1 / || / asked wander cause /' "$work/found" > "$work/kept"; mv "$work/kept" "$work/found"
# The brightest stars and the bodies are laid on the photograph, so that they can be named.
{ grep '^view' "$work/found"; "$programs/names.exe" 2700 < "$(ls "$sky"/stars_0_0v0_*.cat | head -n 1)" | tr -d '\r' | sed 's/^star/sight star picture 0/'
    grep '^sight body' "$work/found" | sed 's/^sight body/sight body picture 0/' || true; } | "$programs/place.exe" | tr -d '\r' | grep ' x10 ' > "$work/named" || true
{ grep '^view' "$work/found"; cat "$work/named"; grep -v '^view\|^sight body' "$work/found"; } > "$work/told"
finish
