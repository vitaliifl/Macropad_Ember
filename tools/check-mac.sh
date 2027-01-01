#!/bin/bash
# What a build machine without a macropad can tell about the Mac version: tools/check-mac.sh MacropadEmber-mac.zip
# It installs the app, so it isn't meant for your own Mac.
set -uo pipefail
zip=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); bad=0
ok() { if eval "$2"; then echo "ok    $1"; else echo "WRONG $1"; bad=1; fi; }
work=$(mktemp -d); ditto -x -k "$zip" "$work"; from="$work/Macropad Ember.app"
home="$HOME/Library/Application Support/Macropad Ember"; agent="$HOME/Library/LaunchAgents/com.vitaliifl.macropad-ember.plist"
mkdir -p "$home"; echo '{"lang":"uk"}' > "$home/config.json"
running() { pgrep -fl "Macropad Ember.app/Contents/MacOS/macropad9"; }

echo "--- window"; mkdir -p "$work/shots"
M9_DEMO=1 M9_SHOT="$work/shots" "$from/Contents/MacOS/macropad9" --ui & p=$!
for _ in $(seq 60); do kill -0 $p 2>/dev/null || break; sleep 1; done
kill $p 2>/dev/null && echo "window did not finish by itself"
ls -l "$work/shots"; [ -n "${SHOTS:-}" ] && mkdir -p "$SHOTS" && cp "$work/shots/"* "$SHOTS/"
ok "the window draws" '[ -s "$work/shots/s0.png" ]'

echo "--- opened from Downloads"
open --stdout "$work/out" --stderr "$work/err" "$from"; sleep 12; running; cat "$work/out" "$work/err"
ok "the window opens" 'pgrep -f "macropad9 --ui" >/dev/null'
ok "the icon is in the menu bar" '[ "$(running | grep -vc -- --ui)" = 1 ]'
[ -n "${SHOTS:-}" ] && screencapture -x "$SHOTS/opened.png"
pkill -f "macropad9 --ui"
pkill -f "Contents/MacOS/macropad9"; sleep 1
echo "--- the program in front"
M9_WATCH=1 "$from/Contents/MacOS/macropad9" --tray 2> "$work/front" & sleep 4
for a in Calculator TextEdit Safari; do open -a $a; sleep 4; done; open -- "$HOME"; echo "open code $?"; sleep 2; cat "$work/front"
ok "follows the program in front" 'tr "\n" " " < "$work/front" | grep -qi "calculator.*textedit.*safari"'
killall Calculator TextEdit Safari; running
echo "--- install, as its button does"
"$from/Contents/MacOS/macropad9" --install; echo "code $?"; sleep 8; running
installed="/Applications/Macropad Ember.app"; [ -d "$installed" ] || installed="$HOME/Applications/Macropad Ember.app"
ok "copied itself to $installed" '[ -d "$installed" ]'
ok "its signature is whole" 'codesign --verify --strict "$installed"'
ok "runs in the menu bar" 'pgrep -f "$installed/Contents/MacOS/macropad9" >/dev/null'
ok "starts with the system" 'plutil -lint "$agent"'
ps -axo pid,pcpu,rss,command | grep "[m]acropad9"
[ -n "${SHOTS:-}" ] && screencapture -x "$SHOTS/screen.png"
pkill -f "macropad9 --ui"; sleep 1; n=$(pgrep -f "Contents/MacOS/macropad9" | wc -l)
open "$installed"; sleep 5; running
ok "opening it again doesn't start a second copy in the menu bar" '[ "$(pgrep -f "Contents/MacOS/macropad9" | wc -l)" -le $((n+1)) ]'
ok "no crash reports" '! ls "$HOME/Library/Logs/DiagnosticReports" 2>/dev/null | grep -i macropad'
ok "opening it again shows the window" 'pgrep -f "macropad9 --ui" >/dev/null'
echo "--- update over itself"
"$from/Contents/MacOS/macropad9" --install; echo "code $?"; sleep 6; running
ok "one copy after an update" '[ "$(running | grep -vc -- --ui)" = 1 ]'
pkill -f "Contents/MacOS/macropad9"
for f in "$HOME/Library/Logs/DiagnosticReports"/macropad9*; do [ -f "$f" ] && head -c 3000 "$f"; done
exit $bad
