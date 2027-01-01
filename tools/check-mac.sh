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
M9_DEMO=1 M9_SHOT="$work/shots" "$from/Contents/MacOS/macropad9" settings & p=$!
for _ in $(seq 60); do kill -0 $p 2>/dev/null || break; sleep 1; done
kill $p 2>/dev/null && echo "window did not finish by itself"
ls -l "$work/shots"; [ -n "${SHOTS:-}" ] && mkdir -p "$SHOTS" && cp "$work/shots/"* "$SHOTS/"
ok "the window draws" '[ -s "$work/shots/s0.png" ]'

echo "--- install"; open "$from"; sleep 12; running
installed="/Applications/Macropad Ember.app"; [ -d "$installed" ] || installed="$HOME/Applications/Macropad Ember.app"
ok "copied itself to $installed" '[ -d "$installed" ]'
ok "its signature is whole" 'codesign --verify --strict "$installed"'
ok "runs in the menu bar" 'pgrep -f "$installed/Contents/MacOS/macropad9" >/dev/null'
ok "starts with the system" 'plutil -lint "$agent"'
ps -axo pid,pcpu,rss,command | grep "[m]acropad9"
[ -n "${SHOTS:-}" ] && screencapture -x "$SHOTS/screen.png"
n=$(pgrep -f "Contents/MacOS/macropad9" | wc -l)
open "$installed"; sleep 5; running
ok "opening it again doesn't start a second copy in the menu bar" '[ "$(pgrep -f "Contents/MacOS/macropad9" | wc -l)" -le $((n+1)) ]'
ok "no crash reports" '! ls "$HOME/Library/Logs/DiagnosticReports" 2>/dev/null | grep -i macropad'
pkill -f "Contents/MacOS/macropad9"
exit $bad
