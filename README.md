ONE-SLOT-ITEMS

A [Skyline](https://github.com/skyline-dev/skyline) plugin for **Super Smash Bros. Ultimate (v13.0.5)** and **ARCropolis** that enables **per-costume (`c00`–`c07`) item mods**, allowing different costume slots of a fighter to load different custom item models and textures without replacing vanilla items on every slot.

---

## Features

- **Per-Costume Item Loading (`c00`–`c07`)**: Dynamically serves item files for the costume slot currently loaded in a match while leaving unconfigured slots vanilla.
- **Full Roster Support**: Supports all playable fighters, with automatic fighter detection for common item keys and support for both internal codenames (e.g., `koopajr`, `murabito`, `rockman`) and standard English fighter names (e.g., `Bowser Jr`, `Villager`, `Mega Man`).
- **Optional Skin-Mod Binding**: Optionally tie an item pack to a specific enabled fighter skin mod in ARCropolis (`sd:/ultimate/mods/<skin_folder>`), useful if you alternate between multiple skin mods on the same slot.
- **Smart Ditto Match Handling**:
  - **1 modded slot vs. vanilla slot(s)**: Deterministically loads the modded slot's item.
  - **2+ modded slots in a ditto**: Randomly selects one of the active modded participants at match start and keeps that choice locked across all files and items for the entire match (re-rolling on the next match).
- **Clean Boot Logging**: Writes diagnostics to `sd:/ultimate/one-slot-items/debug.log` (automatically cleared on each game boot).

---

## Requirements

- **Super Smash Bros. Ultimate v13.0.5**
- **Skyline**
- **ARCropolis** (API `>= 1.5`; `>= 1.8` recommended for per-skin mod detection)
- *(Optional)* **new-dir-files** (or equivalent unshared/file-addition support) — only needed if your item mods introduce **new custom `.nutexb` filenames** that do not exist in vanilla `data.arc`.

---

## Installation

1. Download `libone_slot_items.nro` from the [Releases](https://github.com/8455MB/one-slot-items/releases) page (or build it from source).
2. Copy `libone_slot_items.nro` to:
   ```text
   sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libone_slot_items.nro
