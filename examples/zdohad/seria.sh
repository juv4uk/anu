#!/bin/sh
# Takes pictures one after another from the simulated camera of INDIGO and feeds them to next.anu.
# Usage: seria.sh PROGRAMS [COUNT EXPOSURE]
#   PROGRAMS  a folder with fits.exe, crop.exe and next.exe (anu build X.anu X.exe)
#   COUNT     pictures, 130 without it: next.anu counts its errors from the 100th on
#   EXPOSURE  seconds, 0.5 without it
# The server must run on this computer, with the camera:
#   indigo_server -- --disable-bonjour indigo_ccd_simulator
# Set INDIGO to its bin folder if it is not ~/tools/indigo/bin. The pictures are kept in a
# temporary folder (3.8 MB each) and removed at the end. Only the own camera is touched.
# The values 1000 and 8 given to crop fit the sky of this simulator, not a real camera.
set -eu
programs=$1; count=${2:-130}; exposure=${3:-0.5}
tool="${INDIGO:-$HOME/tools/indigo/bin}/indigo_prop_tool.exe"
camera="CCD Imager Simulator"
work=$(mktemp -d)
set_to() { timeout 20 "$tool" set -t 2 "$camera.$1" >/dev/null 2>&1 || { echo "INDIGO did not take $1" >&2; exit 1; }; }
finish() {
    timeout 20 "$tool" set -t 2 "$camera.CCD_UPLOAD_MODE.CLIENT=ON" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap finish EXIT
folder=$work
if command -v cygpath >/dev/null 2>&1; then folder="$(cygpath -w "$work")\\"; fi
set_to "CONNECTION.CONNECTED=ON"
set_to "CCD_IMAGE_FORMAT.FITS=ON"
set_to "CCD_LOCAL_MODE.DIR=$folder"
set_to "CCD_UPLOAD_MODE.LOCAL=ON"
set_to "CCD_STREAMING.EXPOSURE=$exposure;COUNT=$count"
# Wait until all pictures are there; give up when none has come for half a minute.
had=0; still=0
while [ "$had" -lt "$count" ]; do
    sleep 2
    have=$(ls "$work" | wc -l)
    if [ "$have" -eq "$had" ]; then still=$((still + 2)); else still=0; fi
    if [ "$still" -ge 30 ]; then echo "only $have of $count pictures came" >&2; exit 1; fi
    had=$have
done
sleep 2
for f in "$work"/*.fits; do
    "$programs/fits.exe" points < "$f" | "$programs/crop.exe" 1600 1200 1000 8
    rm "$f"
done | "$programs/next.exe"
