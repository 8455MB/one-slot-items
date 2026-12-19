# ONE-SLOT-ITEMS

[![Release](https://img.shields.io/github/v/release/8455MB/one-slot-items?style=for-the-badge)](https://github.com/8455MB/one-slot-items/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/8455MB/one-slot-items/total?style=for-the-badge)](https://github.com/8455MB/one-slot-items/releases)
[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=000000)](https://www.buymeacoffee.com/8455mb)

A Skyline plugin (`.nro`) for **Super Smash Bros. Ultimate** (v13.0.5) with **ARCropolis** that enables **per-costume (`c00`–`c255`) and per-skin item replacements** without overwriting vanilla items across every costume slot.

---

## Features

- **Full Extra-Slot Support (`c00`–`c255`)**: Works on vanilla slots (`c00`–`c07`) and ARCropolis extra costume slots (`c08`, `c09`, `c15`, `c100`, up to `c255`).
- **Zero-Config Auto-Discovery (`c01`–`c255`)**: Automatically detects enabled mods in `sd:/ultimate/mods/` containing `item/<item_name>/.../c01..=c255` folders — no config file needed for standard or extra-slot item mods.
- **Single-Folder Setup**: Place the `item/` folder directly inside your fighter skin mod folder (e.g., `sd:/ultimate/mods/Link - C08 - Hero of the Wild Set/item/linkbomb/model/body/c08/...`). Enabling or switching skins in ARCropolis automatically toggles the item with it.
- **Optional `item_config.txt`**: Still supported for `c00` overrides, shared/generic items, or separate `(ITEMS)` folders tied to specific skins via `skin_mod_folder`.
- **Random & `config.json` Compatible**: Works with Random character selection and mods using `config.json` / `new-dir-files`.
- **Mirror Match Support**: Picks one active modded variant consistently for the match when multiple slots of the same fighter are loaded.
- **Zero-Overhead Release Build**: Uses a 256-bit slot bitmask, precomputed Hash40 probes (only `c00`–`c07` plus registered `c08+` slots), direct-to-buffer SD reads, and no debug logging by default.

---

## Requirements

- **Super Smash Bros. Ultimate** v13.0.5
- **Skyline** + **ARCropolis** (with Skyline plugin support enabled)

---

## Installation

1. Download `one-slot-items.nro` from the [Latest Release](https://github.com/8455MB/one-slot-items/releases/latest).
2. Copy it to your Switch SD card (or emulator SD directory):
   ```text
   sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/one-slot-items.nro
   ```
3. Place your item files in the target slot folder (`c01`–`c255`, or `c00` via `item_config.txt`), e.g.:
   ```text
   sd:/ultimate/mods/My Skin Mod/item/linkbomb/model/body/c08/
   ```
4. Enable the mod in ARCropolis and launch the game.

---

## Usage

### Option A: Zero-Config (Recommended for `c01`–`c255`)

No `item_config.txt` is required for `c01`–`c255` (including ARCropolis extra slots like `c08`, `c09`, etc.).

1. Put your modded item files in `item/<item_name>/model/body/cXX/` (e.g., `c01`, `c05`, or `c08`).
2. Either:
   - Put the `item/` folder **inside the fighter skin mod itself** (recommended — switching skins in ARCropolis switches the item too), **or**
   - Keep it in its own enabled mod folder alongside a `fighter/<fighter>/` folder or a recognized fighter item key (e.g., `linkbomb`, `mechakoopa`, `kroolcrown`, `metalblade`, `banana`, `diddypeanuts`, `buddybomb`, `pacmanapple`, `poweresa`, etc.).
3. Enable the mod in ARCropolis.

> **Note:** Item files in `c01`–`c255` are read directly from the SD card when loaded, so you do not need to add item paths to ARCropolis's `config.json`.

---

### Option B: `item_config.txt` (For `c00`, Separate Item Folders, or Custom Pairing)

Use this file if you want to override `c00`, use shared items without an auto-inferred fighter, or keep separate `(ITEMS)` folders paired with specific skins:

```text
sd:/ultimate/one-slot-items/item_config.txt
```

#### Format

```ini
# <item_key>,<item_mod_folder>,<slot>[,<fighter>[,<skin_mod_folder>]]
```

- **`item_key`**: Folder name under `item/` (e.g., `linkbomb`, `linkarrow`, `mechakoopa`, `metalblade`, `banana`, `diddypeanuts`, `kroolcrown`, `buddybomb`).
- **`item_mod_folder`**: Folder name inside `sd:/ultimate/mods/` containing the item files.
- **`slot`**: Costume slot `c00` through `c255` (`cNN` or `cNNN`, e.g., `c01`, `c08`, `c105`).
- **`fighter`** *(optional)*: Fighter codename (e.g., `link`, `koopajr`, `rockman`, `diddy`, `krool`, `pacman`, `buddy`) or common alias (`bowserjr`, `megaman`, `diddykong`, `kingkrool`, `banjo`).
- **`skin_mod_folder`** *(optional)*: Folder name inside `sd:/ultimate/mods/` of the specific skin mod required to activate this item. Useful when multiple skins share the same `cXX` slot in separate `(ITEMS)` folders.

#### Example `item_config.txt`

```ini
# Standard per-slot item mod (vanilla or extra slots)
mechakoopa,Bowser Jr - C01 - Ninji (ITEMS),c01
linkbomb,Link - C08 - Hero of the Wild Set (ITEMS),c08

# c00 override with explicit fighter
banana,Diddy Kong - C00 - Original (ITEMS),c00,diddy

# Per-skin filtering on the same slot (c06)
linkbomb,Link - C06 - SSB4 Link (ITEMS),c06,link,Link - C06 - SSB4 Link
linkbomb,Link - C06 - DFF Warrior of Light (ITEMS),c06,link,Link - C06 - DFF Warrior of Light
```

---

## Building from Source

Requires the Skyline Rust toolchain (`cargo-skyline`).

```bash
# Release build (recommended, no SD logging)
cargo skyline build --release

# Debug logging build (writes sd:/ultimate/one-slot-items/debug.log)
cargo skyline build --release --features debug-log

# Extended fighter slot diagnostics build
cargo skyline build --release --features fighter-diag
```

---

## License

Copyright © 2026 **8455MB**. All Rights Reserved.  
See [LICENSE](LICENSE) for full terms.
