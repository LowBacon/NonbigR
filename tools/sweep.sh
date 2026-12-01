#!/usr/bin/env bash
# Runs tools/bench.sh once per configuration, one after another, and prints the results side by
# side. Each line of the CONFIGS file: <label> <extra play options...>.
#   bash tools/sweep.sh <runtime exe> <configs file>
EXE="$1"; CONFIGS="$2"
BASE="--set VICTORY_MESH_LINK=1 --set VICTORY_MAP_ONCE=1 --set VICTORY_BVH_BUILDER=0 --set VICTORY_CONTROLS=keyboard"
while read -r label rest; do
  [ -z "$label" ] && continue
  case "$label" in \#*) continue;; esac
  rm -f "/e/GTA/HybridGt-work/bench/$label.txt"
  # shellcheck disable=SC2086
  bash /e/GTA/HybridGt/tools/bench.sh "$label" "$EXE" $BASE $rest > "/e/GTA/HybridGt-work/bench/$label.out" 2>&1 < /dev/null
  echo "== $label ($rest)"; head -12 "/e/GTA/HybridGt-work/bench/$label.txt"
done < "$CONFIGS"
