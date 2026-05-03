# squarectl

[![test](https://github.com/kochka/squarectl/actions/workflows/test.yml/badge.svg)](https://github.com/kochka/squarectl-dev/actions/workflows/test.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-6e7781.svg)](https://opensource.org/licenses/MIT)

Use your **Elite SQUARE** cycling controller with indoor cycling apps that don't support it natively: Rouvy, Zwift, MyWhoosh, and any other app that takes keyboard input.

squarectl runs in the background, listens to the SQUARE over Bluetooth, and translates each button press into a keystroke for the app currently in focus. You ride normally; the SQUARE buttons just work.

<p align="center">
  <img src="./squarectl.webp" alt="squarectl demo" width="66%" />
</p>

## Why

The Elite SQUARE talks Bluetooth, but most indoor cycling apps don't pair with it directly. squarectl bridges the gap by impersonating a keyboard, so any app that responds to keys (which is essentially all of them) can be controlled from the handlebars.

## Requirements

- An Elite SQUARE controller
- Windows 10 or 11 (WebView2 runtime : preinstalled on Win11, auto-installed by the installer on Win10)
- Bluetooth
- A cycling app you already use

> macOS and Linux are supported by the codebase but not packaged as releases yet. See [Build from source](#build-from-source).

## Install

Grab the latest `.exe` installer from the [Releases](../../releases) page and run it.

> **Windows SmartScreen warning:** the installer is not code-signed (signing certificates aren't free, and squarectl is a side project). On first launch you'll see a blue *"Windows protected your PC"* screen. Click **More info** → **Run anyway**. You only need to do this once.

## Usage

1. Power on the SQUARE.
2. Launch squarectl. It stays open in the background.
3. Pick the profile matching your cycling app from the dropdown (Rouvy, Zwift, MyWhoosh, or any custom profile).
4. Launch your cycling app and bring its window to the front.
5. Ride. The SQUARE buttons now drive the app via the keyboard mapping.

> **Zwift on Windows:** Zwift ignores keystrokes from squarectl unless squarectl is launched with admin rights. Right-click squarectl → **Run as administrator**.

## Profiles

Each profile is a small TOML file mapping SQUARE buttons to keys. Three are bundled out of the box (Rouvy, Zwift, MyWhoosh) and you can drop in your own.

**Where they live (Windows):**
```
%APPDATA%\org.kochka.squarectl\profiles\
```

**What a profile looks like:**

```toml
[profile]
name = "Rouvy"
description = "Default mapping for Rouvy"

[buttons]
# D-pad
Up              = "up"
Down            = "down"
Left            = "left"
Right           = "right"

# Face buttons
A               = "return"
B               = "escape"
Triangle        = "space"
Square          = "h"

# Left shifter
LeftCampagnolo  = "left"
LeftBrake       = ["1", "6"]   # toggle: alternates "1" and "6" each press
LeftShift1      = ""           # unmapped
```

**Mapping forms:**

| Form | Effect |
|---|---|
| `Button = "key"` | A single key tap. |
| `Button = ["k1", "k2"]` | Toggle: alternates `k1` and `k2` on every press. Useful for things like switching between two gear groups. |
| `Button = ""` | Button is intentionally unmapped, no key sent. |

**Available key names:** `up`, `down`, `left`, `right`, `return`, `escape`, `space`, `tab`, `backspace`, single letters (`a`–`z`) and digits (`0`–`9`).

**Mouse wheel:** `scroll_up`, `scroll_down`, `scroll_left`, `scroll_right` (one press scrolls roughly one physical wheel notch).

**SQUARE buttons:** `Up`, `Down`, `Left`, `Right`, `A`, `B`, `Triangle`, `Square`, `Circle`, `X`, `Y`, `Z`, `LeftCampagnolo`, `LeftBrake`, `LeftShift1`, `LeftShift2`, `RightCampagnolo`, `RightBrake`, `RightShift1`, `RightShift2`.

### Add or edit a profile

1. Copy an existing `.toml` in the profiles folder, or create a new one. The filename should be lowercase / snake_case (e.g. `my_setup.toml`); the user-facing profile name comes from the `name` field inside.
2. Edit the `[buttons]` section.
3. Restart squarectl. The new profile appears in the dropdown.

## Build from source

Only needed if you're on macOS or Linux, or want to tweak the code. Requires [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/) and [pnpm](https://pnpm.io/).

```sh
pnpm install
pnpm tauri build
```

The bundled app lands in `src-tauri/target/release/bundle/`.

On **macOS**, squarectl needs *Accessibility* permission (to simulate keystrokes) and *Bluetooth* permission the first time it runs. Both are prompted by the OS.

## License

[MIT](LICENSE) — do whatever you want with it.

## Disclaimer

squarectl is an independent project. It is not affiliated with or endorsed by Elite, Rouvy, Zwift, or MyWhoosh.
