#!/usr/bin/env bash
# NonbigR automated bench: no hands needed.
#
#   bash tools/bench.sh <label> <runtime exe> [extra play options...]
#
# Starts the game through `play` with the test folders below, presses Enter every 4 s until the
# world draws (1,000+ draws a frame), then walks a fixed route (the same every run, so runs
# compare), measures WORLD_SECONDS of world frames from the runtime's own per-second lines and
# closes the game. Keys are real key presses into the game's window, brought to the front
# (tools/press.ps1): the title reads keys only while its window has focus, and its start screen
# did not take the runtime's scripted keys (VICTORY_KEYS_FILE). The 20 minutes the world has to
# come in count from the title's first frame (a preload before it does not count).
# Copied test saves only; the original saves are never used. Every run starts from the same save
# (SAVE_FROM, copied fresh), so runs compare. DATA_DIR=<folder> uses a save folder as it is (an
# empty one: a new game from the start, with its cutscenes). A picture of the window
# is saved every 30 s of world.
#
# Every run gets its own folder, bench/runs/<label>-<time>/, with:
#   result.json   machine-readable: status, exit code, log, loading and world seconds, fps per
#                 5-s interval (median / p10 / slowest), frame times, frame breakdown, GPU errors
#   summary.txt   the same for people (also copied to bench/<label>.txt for sweep.sh)
#   play.log      the runtime's console output; keys (what was pressed); pictures
# The run's log is the one the runtime names on its first line ("Log: ..."), so a log of another
# run is never read (the logs folder is capped: old files go as new ones come). A run is
# "complete" only when it measured WORLD_SECONDS of world and ended because the bench closed it;
# otherwise "crashed" (the runtime reported a failure), "ended" (the game went away without one),
# or "no-world" (no world in time).
set -u
LABEL="$1"; EXE="$2"; shift 2
WORK=/e/GTA/HybridGt-work
STAMP=$(date +%Y%m%d-%H%M%S)
RUN="$WORK/bench/runs/$LABEL-$STAMP"; mkdir -p "$RUN"
printf '%s\n' "$EXE $*" > "$RUN/command"
WORLD_SECONDS=${WORLD_SECONDS:-180}
KEYS="$RUN/keys"; : > "$KEYS"
for v in $(env | grep -o "^VICTORY_[A-Z_0-9]*"); do unset "$v"; done
export VICTORY_HOME='E:/GTA/HybridGt-work/home-nvidia4'
export VICTORY_GAME_DIR='E:/GTA/GTA6.Xbox.v1.0.2.1'
export VICTORY_CACHE_DIR='E:/GTA/HybridGt-work/cache-nvidia4'
# The save every run starts from: SAVE_FROM (default data-bench-base), copied fresh into
# data-run, since the game autosaves into its folder and the next run would start where this
# one ended (another place, time of day and weather: runs that do not compare). DATA_DIR uses a
# folder as it is instead (a new game's, say).
SAVE_FROM="${SAVE_FROM:-$WORK/data-bench-base}"
if [ -z "${DATA_DIR:-}" ] && [ -d "$SAVE_FROM" ]; then
  rm -rf "$WORK/data-run" && cp -r "$SAVE_FROM" "$WORK/data-run"
  DATA_DIR="$(cygpath -m "$WORK/data-run")"
  echo "save: a fresh copy of $SAVE_FROM" >> "$RUN/command"
fi
export VICTORY_DATA_DIR="${DATA_DIR:-E:/GTA/HybridGt-work/data-nvidia}"
export VICTORY_STREAMLINE_DIR='E:/GTA/HybridGt-work/victory-nvidia/nvidia-sdk/Streamline/bin/x64'
export VICTORY_LOG=info
for v in ${BENCH_ENV:-}; do export "${v?}"; done
PRESS="$(cygpath -w /e/GTA/HybridGt/tools/press.ps1)"
NAME="$(basename "$EXE" .exe)"
press() { powershell -NoProfile -ExecutionPolicy Bypass -File "$PRESS" "$NAME" "$@" > /dev/null 2>&1; }
strip() { sed 's/\x1b\[[0-9;]*m//g' "$1"; }
"$EXE" play 'E:/GTA/GTA6.Xbox.v1.0.2.1/game_scarlett_master.exe' "$@" > "$RUN/play.log" 2>&1 &
pid=$!
started=$(date +%s)
first_frame=0
log=""
world=0
closed_by_bench=0
reason=""
route=""
while :; do
  sleep 4
  now=$(date +%s)
  if ! kill -0 "$pid" 2>/dev/null; then
    reason="the game ended before the bench finished"; break
  fi
  if [ -z "$log" ]; then
    named=$(sed -n 's/^Log: //p' "$RUN/play.log" | head -1 | tr -d '\r')
    [ -n "$named" ] && log=$(cygpath -u "$named")
  fi
  [ -z "$log" ] && continue
  [ -f "$log" ] || continue
  if [ "$world" = 0 ]; then
    if [ "$first_frame" = 0 ] && strip "$log" | grep -aq "host: [0-9.]* fps, "; then
      first_frame=$now
    fi
    if strip "$log" | grep -a "host: [0-9.]* fps, " | grep -qE ", [0-9]{4,} draws/frame"; then
      world=$now
      # The route, from the world's first frame: walk, turn, walk, turn (held keys, in the
      # background while the bench measures).
      ( sleep 20; press W 10000; sleep 10; press Right 4000; sleep 16; press W 10000; sleep 10
        press Left 4000; sleep 16; press W 10000; sleep 10; press Right 4000 ) &
      route=$!
      echo "route: W 10 s at 20 s, Right 4 s, W 10 s, Left 4 s, W 10 s, Right 4 s (16-20 s apart)" >> "$KEYS"
    else
      if [ "$first_frame" != 0 ]; then
        [ $((now - first_frame)) -gt 1200 ] && { reason="no world 20 min after the first frame"; break; }
        press Enter
        echo "Enter at $((now - started)) s" >> "$KEYS"
      fi
      [ $((now - started)) -gt 3600 ] && { reason="no world after an hour"; break; }
      continue
    fi
  fi
  # A picture every 30 s of world (lighting, reflections, what the game shows).
  since=$((now - world))
  if [ $((since / 30)) -gt "${shots:-0}" ]; then
    shots=$((since / 30))
    powershell -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w /e/GTA/HybridGt/tools/shot.ps1)" "$NAME" "$(cygpath -w "$RUN/shot-$shots.png")" > /dev/null 2>&1
  fi
  [ "$since" -ge "$WORLD_SECONDS" ] && { closed_by_bench=1; break; }
done
ended=$(date +%s)
[ -n "$route" ] && kill "$route" 2>/dev/null
if kill -0 "$pid" 2>/dev/null; then
  taskkill //IM "$NAME.exe" > /dev/null 2>&1
  for _ in 1 2 3 4 5 6 7 8 9 10; do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
  taskkill //F //IM "$NAME.exe" > /dev/null 2>&1
fi
wait "$pid" 2>/dev/null; code=$?
python "$(cygpath -w /e/GTA/HybridGt/tools/bench_report.py)" \
  --run "$(cygpath -w "$RUN")" --label "$LABEL" --log "${log:+$(cygpath -w "$log")}" \
  --started "$started" --world "$world" --ended "$ended" --exit-code "$code" \
  --closed-by-bench "$closed_by_bench" --want "$WORLD_SECONDS" --reason "$reason"
cp "$RUN/summary.txt" "$WORK/bench/$LABEL.txt"
cat "$RUN/summary.txt"
