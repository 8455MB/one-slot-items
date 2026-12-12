## ONE-SLOT-ITEMS

[![Release](https://img.shields.io/github/v/release/8455MB/one-slot-items?style=for-the-badge)](https://github.com/8455MB/one-slot-items/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/8455MB/one-slot-items/total?style=for-the-badge)](https://github.com/8455MB/one-slot-items/releases)
[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=000000)](https://www.buymeacoffee.com/8455MB)

A Skyline plugin (`.nro`) for **Super Smash Bros. Ultimate** (v13.0.5) with **ARCropolis** that enables **per-costume (`c00`–`c07`) and per-skin item replacements** without overwriting vanilla items across every costume slot.

---

## Features

- **Zero-Config Auto-Discovery (`c01`–`c07`)**: Automatically detects enabled mods in `sd:/ultimate/mods/` that contain `item/<item_name>/.../c01..=c07` paths — no configuration file required for standard costume-slotted item mods.
- **Put Items Directly Inside Your Skin Mod**: You can place the `item/` folder directly inside a fighter skin mod folder (e.g., `sd:/ultimate/mods/Link - C06 - SSB4 Link/item/linkbomb/model/body/c06/...`). When you enable or switch skins in ARCropolis, the matching item automatically activates or deactivates with it.
- **Optional `item_config.txt`**: Still supported for `c00` overrides, shared/generic items, or keeping item mods in separate folders paired via `skin_mod_folder`.
- **Mirror Match Support**: Detects when multiple slots of the same fighter are loaded in a match and consistently picks one active modded variant for the match (instead of glitching between skins mid-game).
- **Zero-Overhead Release Build**: Uses precomputed Hash40 probes, bitmask slot tracking, direct-to-buffer file reads, and compiles with all debug logging disabled by default.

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
3. Make sure your costume item files are placed in their target slot folder (`c01`–`c07`, or `c00` via `item_config.txt`), e.g.:
   ```text
   sd:/ultimate/mods/My Skin Mod/item/linkbomb/model/body/c05/
   ```
4. Enable the mod in ARCropolis and launch the game.

---

## Usage

### Option A: Zero-Config (Recommended for `c01`–`c07`)

For any costume slot from `c01` to `c07`, you do **not** need `item_config.txt`.

1. Place your modded item files inside `item/<item_name>/model/body/cXX/` (for example, `c01` or `c05`).
2. You can either:
   - Place the `item/` folder **inside the skin mod itself** (recommended — switching skins in ARCropolis automatically switches the item too), **or**
   - Keep it in its own enabled mod folder alongside a `fighter/<fighter>/` folder or a recognized fighter item key (e.g. `linkbomb`, `mechakoopa`, `kroolcrown`, `metalblade`, `banana`, `diddypeanuts`, `pacmanapple`, `poweresa`, etc.).
3. Enable the mod in ARCropolis.

> **Tip for `new-dir-files` / `config.json` item mods:** If an item mod uses custom meshes or extra files not present in vanilla `c00`, make sure the mod keeps ARCropolis's `config.json` (`new-dir-files`) or follows standard ARCropolis file replacement rules for its costume slot.

---

### Option B: `item_config.txt` (For `c00`, Separate Item Folders, or Custom Pairing)

If you want to override `c00`, use a shared item whose owner fighter isn't auto-inferred, or keep item mods in separate `(ITEMS)` folders linked to specific skins, create:

```text
sd:/ultimate/one-slot-items/item_config.txt
```

#### Format

```ini
# <fighter>|<slot>|<item_name>|<item_mod_folder>[|<skin_mod_folder>]
```

- **`fighter`**: Fighter codename (e.g. `link`, `koopajr`, `rockman`, `diddy`, `krool`, `pacman`) or common alias (`bowserjr`, `megaman`, `diddykong`, `kingkrool`).
- **`slot`**: Costume slot `c00` through `c07` (or `0`–`7`).
- **`item_name`**: Folder name under `item/` (e.g. `linkbomb`, `linkarrow`, `mechakoopa`, `metalblade`, `banana`, `diddypeanuts`, `kroolcrown`).
- **`item_mod_folder`**: Folder name inside `sd:/ultimate/mods/` containing the item files.
- **`skin_mod_folder`** *(optional)*: Folder name inside `sd:/ultimate/mods/` of the specific skin mod required to activate this item (use `*` or omit to match any skin in that slot). Ideal when you have multiple skins installed for the same `cXX` slot in separate `(ITEMS)` folders.

#### Example `item_config.txt`

```ini
# Standard per-slot item mod
koopajr|c01|mechakoopa|Bowser Jr - C01 - Ninji (ITEMS)
link|c05|linkbomb|Link - C05 - N64 Link (ITEMS)
link|c05|linkarrow|Link - C05 - N64 Link (ITEMS)

# c00 override (requires item_config.txt)
diddy|c00|banana|Diddy Kong - C00 - Original (ITEMS)

# Per-skin filtering on the same slot (c06)
link|c06|linkbomb|Link - C06 - SSB4 Link (ITEMS)|Link - C06 - SSB4 Link
link|c06|linkbomb|Link - C06 - DFF Warrior of Light (ITEMS)|Link - C06 - DFF Warrior of Light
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
