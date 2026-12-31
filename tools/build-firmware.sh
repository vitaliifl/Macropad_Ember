#!/bin/sh
# Builds the firmware: tools/build-firmware.sh [folder for vial-qmk]. Needs git, make, python3 with qmk, arm-none-eabi-gcc.
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
qmk=${1:-$root/target/vial-qmk}
if [ ! -d "$qmk" ]; then
  git init -q "$qmk"
  git -C "$qmk" fetch -q --depth 1 https://github.com/vial-kb/vial-qmk dd43959ae5c08d8a28d38a1acf7b04e86b14a344
  git -C "$qmk" checkout -q FETCH_HEAD
  git -C "$qmk" submodule update --init --depth 1 lib/chibios lib/chibios-contrib lib/pico-sdk lib/printf lib/lufa lib/lvgl
fi
rm -rf "$qmk/keyboards/drukariam"
mkdir -p "$qmk/keyboards/drukariam" "$root/dist"
cp -r "$root/firmware/macropad9" "$qmk/keyboards/drukariam/"
make -C "$qmk" drukariam/macropad9:vial SKIP_GIT=1
cp "$qmk/drukariam_macropad9_vial.uf2" "$root/dist/MacropadEmber.uf2"
