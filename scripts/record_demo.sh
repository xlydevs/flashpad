#!/bin/bash
# Records docs/demo.gif from --demo data (macOS only), the GUI counterpart of a vhs tape.
# It launches Flashpad, drives it with System Events keystrokes, captures the window
# after each step and joins the frames with ffmpeg, each one held for its own time.
#
# Needs ffmpeg, and Accessibility + Screen Recording permission for your terminal.
# Usage: ./scripts/record_demo.sh
set -euo pipefail
cd "$(dirname "$0")/.."

BIN=src-tauri/target/release/flashpad
OUT=docs/demo.gif
W=1400 H=820

(cd src-tauri && cargo build --release --quiet)
TMP=$(mktemp -d)
"$BIN" --demo --lang en >/dev/null 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true; rm -rf "$TMP"' EXIT

pause() { perl -e "select(undef,undef,undef,$1)"; }
sys() { osascript -e "tell application \"System Events\" to tell process \"flashpad\" to $1" >/dev/null; }

# Wait for the window (the first launch of a new build can take a few seconds).
for _ in $(seq 1 40); do
  osascript -e 'tell application "System Events" to count windows of process "flashpad"' 2>/dev/null | grep -qv '^0$' && break
  pause 0.25
done
pause 0.5
sys "set frontmost to true"
sys "set position of window 1 to {80, 60}"
sys "set size of window 1 to {$W, $H}"
pause 0.5

WID=$(osascript -l JavaScript -e '
ObjC.import("CoreGraphics");
const l = ObjC.castRefToObject($.CGWindowListCopyWindowInfo($.kCGWindowListOptionOnScreenOnly, 0));
let id = "";
for (let i = 0; i < l.count; i++) {
  const w = l.objectAtIndex(i);
  if (ObjC.unwrap(w.objectForKey("kCGWindowOwnerName")) === "flashpad" &&
      ObjC.unwrap(w.objectForKey("kCGWindowLayer")) === 0) {
    id = ObjC.unwrap(w.objectForKey("kCGWindowNumber")); break;
  }
}
id')
[ -n "$WID" ] || { echo "Flashpad window not found" >&2; exit 1; }

N=0
LIST="$TMP/list.txt"
# shot <seconds>: capture the window and hold that frame for <seconds> in the GIF.
shot() {
  pause 0.25
  local f="$TMP/$(printf %04d $N).png"
  screencapture -x -o -l"$WID" "$f"
  printf "file '%s'\nduration %s\n" "$f" "$1" >>"$LIST"
  N=$((N + 1))
}
key() {
  if [ -n "${2:-}" ]; then sys "keystroke \"$1\" using {$2}"; else sys "keystroke \"$1\""; fi
}
type_slow() {
  local s=$1 i
  for ((i = 0; i < ${#s}; i++)); do key "${s:i:1}"; shot 0.12; done
}

shot 2.5                                  # welcome.md, three demo tabs
key f "command down"; shot 0.8            # find bar
type_slow "fast"; shot 2.0                # matches highlighted, "1 of 3"
sys "key code 36"; shot 1.0               # Enter: next match
sys "key code 36"; shot 1.5
key f "command down, option down"; shot 1.0   # replace row
type_slow "quick"; shot 1.5
sys "key code 36 using {command down}"; shot 3.0   # replace all
sys "key code 53"; shot 1.5               # Esc
key t "command down"; shot 1.0            # new tab
type_slow "Hello from Flashpad."; shot 3.5
# ffmpeg's concat demuxer needs the last file listed twice to honour its duration.
printf "file '%s'\n" "$TMP/$(printf %04d $((N - 1))).png" >>"$LIST"

mkdir -p docs
ffmpeg -loglevel error -y -f concat -safe 0 -i "$LIST" \
  -vf "scale=$W:-1:flags=lanczos,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=none" \
  -fps_mode vfr "$OUT"

# Leave the app without the unsaved-changes prompt.
kill $PID 2>/dev/null || true
echo "Done: $OUT ($(du -h "$OUT" | cut -f1))"
