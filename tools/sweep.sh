#!/usr/bin/env bash
# Runs tools/bench.sh once per configuration, one after another, and prints the results side by
# side. Each line of the CONFIGS file: <label> <extra play options...>.
#   bash tools/sweep.sh <runtime exe> <configs file>
EXE="$1"; CONFIGS="$2"
# Controls stay the runtime's own choice (auto): a pad works, and the bench's Enter drives the
# menus through the stand-in pad the keys make.
BASE="--set VICTORY_MESH_LINK=1 --set VICTORY_MAP_ONCE=1 --set VICTORY_BVH_BUILDER=0"
while read -r label rest; do
  [ -z "$label" ] && continue
  case "$label" in \#*) continue;; esac
  rm -f "/e/GTA/NonbigR-work/bench/$label.txt"
  # shellcheck disable=SC2086
  bash /e/GTA/NonbigR/tools/bench.sh "$label" "$EXE" $BASE $rest > "/e/GTA/NonbigR-work/bench/$label.out" 2>&1 < /dev/null
  echo "== $label ($rest)"; head -12 "/e/GTA/NonbigR-work/bench/$label.txt"
done < "$CONFIGS"
