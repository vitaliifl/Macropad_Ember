# Macropad Ember

**English** · [Українська](README.uk.md)

A 3D-printed macropad with nine keys, a big knob in a ring of light, and a small screen that always tells you what each key does. It runs on a Raspberry Pi Pico.

<img src="docs/images/pad.jpg" width="560" alt="Macropad Ember on a desk">

- **Nine mechanical keys**, up to three actions each: one, two or three presses.
- **Eight layers** that switch by themselves when you change programs on the computer.
- **A screen with a face.** It shows key labels, volume and the playing track, and looks around or naps when idle.
- **15 LEDs** under the keys and around the knob, 18 effects, and a current limit that keeps USB safe.
- **A program for Windows and macOS** to set everything up, in English and Ukrainian.
- **Updates in one click**, for the program and for the pad.

![Screens of the pad](docs/images/screens.en.png)

<p><img src="docs/images/pad-awake.jpg" width="270" alt="awake"> <img src="docs/images/pad-asleep.jpg" width="270" alt="asleep"> <img src="docs/images/pad-side.jpg" width="270" alt="side"></p>

## Quick start

1. Print the parts, [solder](#wiring) and [assemble](#assembly) the pad.
2. Download `MacropadEmber.uf2` and `MacropadEmber.exe` from [Releases](https://github.com/vitaliifl/Macropad_Ember/releases/latest). For a Mac, see [below](#on-a-mac) where to get the files.
3. Hold **BOOTSEL** on the Pico, plug in USB, and copy `MacropadEmber.uf2` to the `RPI-RP2` drive.
4. Start the program, open **More** and press **Install on this computer**.

The program has no paid certificate, so the system warns you the first time:

- **Windows**: **More info**, then **Run anyway**.
- **macOS**: close the warning, open **System Settings → Privacy & Security**, scroll down and press **Open Anyway**. On macOS 14 and older you can also right-click the program and choose **Open**.

## Using the pad

| Do this | To get this |
|---|---|
| Turn the knob | Volume in the Media layer, zoom in CAD and slicers, scrolling in the browser |
| Press it once, twice, three times | Play or pause, next track, previous track |
| Hold it | Settings: pick a layer, or what the knob changes (brightness, color, effect, speed, saturation) |
| Press a key | What the screen says. Two dots by a label mark a key that does more on two or three presses |

Everything here can be changed. The factory layers are Media, Fusion 360, F13–F21, Slicer, Browser, and two empty ones.

## The program

It sits near the clock, or in the menu bar on a Mac, and uses little memory. The pad also works without it, on any system, with the keys you set last.

![Keys tab](docs/images/app-keys.en.png)

- **Keys**: choose a key or a direction of the knob, then a shortcut, media key, mouse action, or something for the PC to do (start a program, open a folder or site, type a text).
- **Programs**: which layer and light each program gets.
- **Screen**: what to show, and what happens when nobody touches the pad.
- **Light**: effect, color, and when to dim or go out.
- **More**: updates, language, installation, your keys back after a reset.

![Screen tab](docs/images/app-screen.en.png)

The pad also works with [Vial](https://get.vial.today/), except for the second and third press and PC actions.

### On a Mac

> The Mac version is a release candidate. It is on the [list of all releases](https://github.com/vitaliifl/Macropad_Ember/releases), marked **Pre-release**, with firmware 7 that works for both systems.

The program runs on macOS 11 and newer, on Intel and Apple Silicon. The pad notices by itself which system it is plugged into. If it ever gets that wrong, choose the system in **More**.

You set the keys once, and on a Mac they turn into what is usual there:

| On Windows | On a Mac |
|---|---|
| Ctrl+C, Ctrl+V, Ctrl+Z and the like | Cmd+C, Cmd+V, Cmd+Z |
| Win+D, show the desktop | F11 |
| Win+L, lock | Ctrl+Cmd+Q |
| Win+V, clipboard history | Cmd+Space, Spotlight |
| Win+Shift+S, a part of the screen | Ctrl+Shift+Cmd+4 |
| Ctrl+Y, redo | Cmd+Shift+Z |
| Alt+← and Alt+→, back and forward | Cmd+[ and Cmd+] |

macOS asks for two permissions, and only when they are needed: **Accessibility** to type a text from a key, and **removable volumes** to update the pad. The playing track is shown for Music and Spotify.

### Updates

Once a day the program asks GitHub for a newer release and sends nothing about you. You can turn this off in **More**. Nothing installs without your click, and only files signed with the author's key are accepted. A pad update keeps your keys, light and settings.

If the pad ever stops answering, unplug it, hold the first key (●) and plug it in again. It shows up as the `RPI-RP2` drive, ready for the firmware. This erases the settings in the pad, and the program can put them back.

## Building one

### Parts

| | Part and exact name | Count | |
|---|---|---|---|
| <img src="docs/images/parts/pico.jpg" width="110" alt=""> | **Raspberry Pi Pico**, SC0915<br>RP2040, no headers. Not Pico W and not Pico 2 | 1 | [find](https://www.google.com/search?tbm=isch&q=Raspberry%20Pi%20Pico%20SC0915) |
| <img src="docs/images/parts/switch.jpg" width="110" alt=""> | **MX blue switch, 3-pin**<br>Any MX-compatible blue switch, mine are cheap no-name ones. A clear top lets the light through | 9 | [find](https://www.google.com/search?tbm=isch&q=MX%20blue%20switch%203%20pin%20clear%20top) |
| <img src="docs/images/parts/encoder.jpg" width="110" alt=""> | **EC11 rotary encoder with push button**<br>5 pins, 20 pulses, M7 thread, 6 mm knurled (plum) shaft, 15 mm long. The nut comes with it | 1 | [find](https://www.google.com/search?tbm=isch&q=EC11%20rotary%20encoder%20push%20button%2015mm%20plum%20shaft%205%20pin) |
| <img src="docs/images/parts/oled.jpg" width="110" alt=""> | **OLED 0.96" 128×64, I2C, SSD1306**<br>4 pins: GND, VDD, SCK, SDA. Board about 27×27 mm | 1 | [find](https://www.google.com/search?tbm=isch&q=OLED%200.96%20I2C%20SSD1306%20128x64%204%20pin%20blue%20GND%20VDD%20SCK%20SDA) |
| <img src="docs/images/parts/strip.svg" width="110" alt=""> | **WS2813 LED strip, 5 V, 60 LEDs/m, IP30**<br>10 mm wide, without silicone. WS2812B fits too | 15 LEDs (25 cm) | [find](https://www.google.com/search?tbm=isch&q=WS2813%20LED%20strip%205V%2060%20LED/m%20IP30%2010mm) |
| <img src="docs/images/parts/resistor.svg" width="110" alt=""> | **Resistor 330 Ω, 0.25 W**<br>Anything from 220 to 470 Ω works | 1 | [find](https://www.google.com/search?tbm=isch&q=330%20ohm%200.25W%20resistor) |
| <img src="docs/images/parts/screws.svg" width="110" alt=""> | **Steel screws**<br>DIN 7985 (pan head) M3×16, M3×8 and M2×4, DIN 965 (countersunk) M3×10 | 4 / 3 / 8 / 4 | [find](https://www.google.com/search?tbm=isch&q=DIN%207985%20DIN%20965%20M3%20screw%20set) |
| <img src="docs/images/parts/feet.svg" width="110" alt=""> | **Self-adhesive rubber feet, 10×2 mm**<br>Round, silicone or polyurethane. Or print [`foot.stl`](models/stl/foot.stl) in TPU and glue them in | 4, and 4 more for the stand | [find](https://www.google.com/search?tbm=isch&q=self%20adhesive%20silicone%20bumper%20feet%2010x2mm%20round) |

Also: wire 28–30 AWG in a few colors (about 5 m), Kapton tape, 1.5–2 mm heat shrink, solder and flux, a Micro-USB cable **with data lines**.

### Printing

Ready projects are in [`models/3mf`](models/3mf), single parts in [`models/stl`](models/stl), and [`models/step`](models/step) is there for changes in CAD.

| File | Material | Contents |
|---|---|---|
| `1_black_parts.3mf` | PETG-CF or PETG, black | Case, base, key plate, knob |
| `2_white_parts.3mf` | PETG, white | LED tray and light ring |
| `keycaps_PrusaSlicer.3mf`, `keycaps_OrcaSlicer_ElegooSlicer.3mf` | PETG-CF or PETG, black and white | Nine two-color keycaps, colors already assigned |
| `3_stand.3mf` | PETG-CF or PETG | Stand, tilts the pad 30° more |

- Layer 0.2 mm, no supports. Walls and infill are set in the projects.
- Each keycap is one model with the symbol inside: extruder 1 is black, extruder 2 is white. In the 3.0 beta of PrusaSlicer use **Import**, not **Open**. For another slicer take `key1_circle.stl` to `key9_bolt.stl`, split the model into parts and give the symbol its color.
- Carbon-filled filament needs a hardened nozzle.
- Print the key plate and one keycap first, and check that a switch clicks in and the cap fits.

The pad on its optional stand:

<img src="docs/images/model.png" width="420" alt="">

### Wiring

![Wiring of the Pico](docs/images/wiring.svg)

The LEDs form one chain. The numbers show its order, seen from above:

<img src="docs/images/led-chain.svg" width="620" alt="Order of the LEDs">

- Connect +5V, GND and DO→DI between neighbors. The strip pieces for the keys are 17 mm, one LED each. The knob gets one uncut piece of six.
- WS2813 also has BI: connect it to GND on the first LED and BO→BI after that. WS2812B doesn't have it.
- The screen takes **3.3 V**. Go by the names on its board, the order of pins differs.
- Knob turns the wrong way? Swap GP11 and GP12.
- LEDs flicker? Shorten the DI wire, use 220 Ω, or add a 74AHCT125 level shifter.

### Assembly

1. Glue the nine LEDs into the tray along the arrows above and solder them together, with 15 cm wires at the start and the end.
2. Click the switches into the key plate, all the same way: light window towards you, pins towards the knob. Join one pin of each into a common GND, and solder a separate wire to each other pin.
3. Screw the plate and tray into the case with four M3×16. They cut their own thread, so go gently.
4. Solder wires to the screen and fasten it with four M2×4, barely tight: the glass is fragile.
5. Solder wires to the encoder and put it into the light ring with its nut. Wrap the six LEDs around the drum, light outwards. Fasten the ring with three M3×8.
6. **Flash the Pico now**, while BOOTSEL is within reach. Then screw it to the base with four M2×4.
7. Solder everything to the Pico with USB unplugged.
8. Check with a multimeter that VBUS and 3V3 are not shorted to GND. Plug in and try the keys, knob, screen and LEDs. If anything gets hot, unplug at once.
9. Close the case with four countersunk M3×10. Add the feet, keycaps and knob.

This is a hobby project, provided as is. If you're new to electronics, have someone experienced look over the wiring before you power it.

## For developers

| Folder | What's inside |
|---|---|
| [`firmware`](firmware) | Keyboard for [vial-qmk](https://github.com/vial-kb/vial-qmk), C. `tools/build-firmware.sh` downloads the right version and builds it |
| [`companion`](companion) | The program for Windows and macOS, Rust and egui. `cargo build --release`, and `tools/build-mac.sh` for the Mac bundle |
| [`models`](models) | STL, STEP and 3MF |
| [`tools`](tools) | Building and signing of releases |

- The USB protocol is described in [`link.h`](firmware/macropad9/keymaps/vial/link.h).
- To release: raise `version` in `companion/Cargo.toml` and, for new firmware, `LINK_FIRMWARE` in `link.h`. Then run **Actions → Release**. A version like `1.3.0-rc.1` becomes a pre-release that nobody gets as an update. It needs the signing key in the `RELEASE_KEY` secret.
- In a fork, make your own key with `python tools/release.py --new-key FILE` and change `REPO` in `companion/src/update.rs`.

## Licences

Firmware: [GPL-2.0-or-later](firmware/LICENSE.md). Program and tools: [MIT](companion/LICENSE). Models and pictures: [CC BY-NC 4.0](models/LICENSE.md), so print them for yourself and friends, but not for sale.
