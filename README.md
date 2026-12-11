## ONE-SLOT-ITEMS

[![Release](https://img.shields.io/github/v/release/8455MB/one-slot-items?include_prereleases&style=flat-square&color=blue)](https://github.com/8455MB/one-slot-items/releases)
[![Downloads](https://img.shields.io/github/downloads/8455MB/one-slot-items/total?style=flat-square&color=brightgreen)](https://github.com/8455MB/one-slot-items/releases)
[![Buy Me a Coffee](https://img.shields.io/badge/support-Buy%20Me%20a%20Coffee-ffdd00?style=flat-square&logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/8455mb)
---

A [Skyline](https://github.com/skyline-dev/skyline) plugin for **Super Smash Bros. Ultimate (v13.0.5)** and **ARCropolis** that enables **per-costume (`c00`–`c07`) item mods**, allowing different costume slots of a fighter to load different custom item models and textures without replacing vanilla items on every slot.

---

## Features

- **Per-Costume Item Loading (`c00`–`c07`)**: Dynamically serves item files for the costume slot currently loaded in a match while leaving unconfigured slots vanilla.
- **Full Roster Support**: Supports all playable fighters, with automatic fighter detection for common item keys and support for both internal codenames (e.g., `koopajr`, `murabito`, `rockman`) and standard English fighter names (e.g., `Bowser Jr`, `Villager`, `Mega Man`).
- **Optional Skin-Mod Binding**: Optionally tie an item pack to a specific enabled fighter skin mod in ARCropolis (`sd:/ultimate/mods/<skin_folder>`), useful if you alternate between multiple skin mods on the same slot.
- **Smart Mirror Match Handling**:
  - **One modded fighter vs. vanilla slot(s)**: Automatically loads the modded slot's item.
  - **Two fighters or more using mods**: Randomly selects one of the active modded participants at match start and keeps that choice locked across all files and items for the entire match (re-rolling on the next match).
- **Clean Boot Logging**: Writes diagnostics to `sd:/ultimate/one-slot-items/debug.log` (automatically cleared on each game boot).

---

## Requirements

- **Super Smash Bros. Ultimate v13.0.5**
- **Skyline**
- **ARCropolis**

---

## Installation

1. Download `libone_slot_items.nro` from the [Releases](https://github.com/8455MB/one-slot-items/releases) page (or build it from source).
2. Copy `libone_slot_items.nro` to:
   ```text
   sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libone_slot_items.nro
3. Create the configuration directory and file:
   ```text
   sd:/ultimate/one-slot-items/item_config.txt
4. Place your item mod folders inside `sd:/ultimate/mods/` as usual, then DISABLE the item mod folders in ARCropolis Mod Manager.
   - Important: `one-slot-items` reads item files directly from `sd:/ultimate/mods/<item_mod_folder>` at runtime. If an item mod remains enabled in ARCropolis, ARCropolis will statically overwrite `c00` for every slot.
   - Your fighter skin mods should remain enabled as normal.

---

## Configuration (item_config.txt)

File location: `sd:/ultimate/one-slot-items/item_config.txt`

Each active line uses comma-separated values:

```text
item_key,item_mod_folder,slot[,fighter[,skin_mod_folder]]
```

Blank lines and lines starting with `#` are ignored.

### Fields

| Field | Required | Description |
| :--- | :---: | :--- |
| `item_key` | Yes | Folder name under `item/` (e.g., `mechakoopa`, `banana`, `linkbomb`, `kroolcrown`, `pacmancherry`, `metalblade`). |
| `item_mod_folder` | Yes | Folder name inside `sd:/ultimate/mods/` containing the item mod (must be **disabled** in ARCropolis). |
| `slot` | Yes | Target fighter costume slot (`c00` through `c07`), matching the `cXX` folder inside your item mod. |
| `fighter` | Optional | Fighter owner of the item. Auto-detected for built-in item keys (see below); required for unlisted keys. |
| `skin_mod_folder` | Optional | Fighter skin mod folder name in `sd:/ultimate/mods/`. When set, the item variant is only used if that skin mod is currently enabled in ARCropolis. |

### Built-in `item_key` Auto-Detection

The 4th field (`fighter`) can be omitted for the following item keys:

- **Pac-Man**: `pacmanapple`, `pacmanbell`, `pacmanboss`, `pacmancherry`, `pacmankey`, `pacmanmelon`, `pacmanorange`, `pacmanstrawberry`, `poweresa`
- **Bowser Jr.**: `mechakoopa`
- **Diddy Kong**: `banana`, `diddypeanuts`
- **Link / Young Link / Toon Link**: `linkbomb`, `linkarrow`, `younglinkbomb`, `toonlinkbomb`
- **Peach / Daisy**: `peachdaikon`, `finalpeach`, `daisydaikon`, `finaldaisy`
- **R.O.B.**: `robotgyro`
- **Wario**: `wariobike`, `wariobikea`, `wariobikeb`, `wariobikec`, `wariobiked`, `wariobikee`
- **Robin**: `book`, `thundersword`
- **Mega Man**: `metalblade`
- **Wii Fit Trainer**: `wiifitball`
- **Villager**: `murabitofruit`, `log`, `wood`, `doll`
- **King K. Rool**: `kroolcrown`
- **Snake**: `snakegrenade`, `snakecbox`
- **Simon / Richter**: `simonholywater`, `richterholywater`
- **Banjo & Kazooie**: `buddybomb`
- **Steve**: `pickelobject`, `pickelbomb`

For any other item key, specify the fighter explicitly in the 4th field (e.g., `pikmin` / `olimar`, `shizue` / `isabelle`, `trail` / `sora`, etc.).

### Example - item_config.txt

```ini
# Bowser Jr. — Mechakoopa variants on c01 and c07
mechakoopa,BowserJr_Ninji_Items,c01
mechakoopa,BowserJr_Eggman_Items,c07

# King K. Rool — Crown variant on c04
kroolcrown,KRool_DarkKnight_Items,c04

# Pac-Man — Multiple fruits for c04
pacmancherry,PacMan_Poliwhirl_Items,c04
pacmanstrawberry,PacMan_Poliwhirl_Items,c04
pacmanorange,PacMan_Poliwhirl_Items,c04
pacmanapple,PacMan_Poliwhirl_Items,c04
pacmanmelon,PacMan_Poliwhirl_Items,c04
pacmanboss,PacMan_Poliwhirl_Items,c04
pacmanbell,PacMan_Poliwhirl_Items,c04
pacmankey,PacMan_Poliwhirl_Items,c04

# Explicit fighter example
diddypeanuts,Diddy_CustomPopgun,c03,diddy

# Conditional item tied to a specific enabled fighter skin mod on Link c07
linkbomb,Link_TPMagicArmor_Items,c07,link,Link_TPMagicArmor_Skin
linkarrow,Link_TPMagicArmor_Items,c07,link,Link_TPMagicArmor_Skin
```

---

## Item Mod Folder Structure & Custom Textures

Inside `sd:/ultimate/mods/<item_mod_folder>/`, files must live under `item/<item_key>/.../<slot>/...`, for example:

```text
sd:/ultimate/mods/BowserJr_Ninji_Items/
└── item/
    └── mechakoopa/
        └── model/
            └── body/
                └── c01/
                    ├── model.numdlb
                    ├── model.numshb
                    ├── model.numatb
                    └── def_mechakoopa_001_col.nutexb
```

`one-slot-items` automatically maps the configured `cXX` path to the original `c00` item path used by SSBU in `data.arc`.

### Using Custom-Named `.nutexb` Textures (`new-dir-files`)

In vanilla `data.arc`, item models only contain `c00` and vanilla texture hashes. If an item mod's `model.numatb` references **brand-new `.nutexb` filenames** that do not exist in vanilla `data.arc`, ARCropolis will not automatically allocate file entries for those new textures via standard callbacks alone.

To support custom-named `.nutexb` textures:

1. Install the **`new-dir-files`** Skyline plugin.
2. Create a small **enabled** helper mod in `sd:/ultimate/mods/` (for example, `Item_Custom_Textures/`) containing **only** the custom `.nutexb` texture files placed under `c00`:
   ```text
   sd:/ultimate/mods/Item_Custom_Textures/
   └── item/
       └── <item_key>/
           └── model/
               └── body/
                   └── c00/
                       └── <custom_texture_name>.nutexb
   ```
3. Keep `model.numdlb`, `model.numshb`, `model.numatb`, and vanilla-named `.nutexb` files inside your **disabled** slot-specific item mod folder (`c01`, `c04`, etc.).
4. Enable `Item_Custom_Textures` in ARCropolis while keeping the item mod folder itself disabled.

> **Note:** Make sure custom texture filenames across different item mods on the same `item_key` do not collide if they share the same helper folder, or swap only the `.numatb` per slot to point to unique `.nutexb` names.

---

## Mirror Match Behavior

In *Super Smash Bros. Ultimate*, an item's `c00` asset is loaded once per match into shared memory for that `ItemKind`, meaning two players using the exact same fighter cannot simultaneously render two different custom models for the same item in a single match.

`one-slot-items` handles mirror matches automatically:

- **Modded slot vs. Vanilla slot(s)** (e.g., `c04` vs `c00`): Always selects the modded slot (`c04`).
- **Two or more modded slots** (e.g., `c04` vs `c07`): Randomly picks one of the loaded modded slots for that match and caches the selection across all model/texture/fruit callbacks so the item renders coherently without mixing assets. A new roll occurs on the next match.
- **No modded slots loaded**: Falls back cleanly to vanilla items.

---

## Building from Source

Requires Rust nightly with `cargo-skyline` installed:

```bash
cargo skyline build --release
```

To enable the optional in-match diagnostic polling thread (logs fighter costume changes every 1s to `debug.log`):

```bash
cargo skyline build --release --features fighter-diag
```

---

## Troubleshooting

Check `sd:/ultimate/one-slot-items/debug.log` after running the game (all lines are prefixed with `[OI]`):

- **`CONFIG WARN: ... has no auto-detected fighter`**: The `item_key` is not in the built-in lookup table. Add the fighter name as the 4th field in `item_config.txt`.
- **`ENTRY WARN: mod '...' does not exist`**: Verify the folder name in `sd:/ultimate/mods/` matches the 2nd field in `item_config.txt` (case-sensitive).
- **`ENTRY WARN: entry '...' produced no files`**: Make sure the folder structure inside your mod matches `item/<item_key>/.../<slot>/...`.
- **`CALLBACK #...: INSUFFICIENT BUFFER`**: One variant file is larger than the maximum declared buffer size at boot. Double-check that all configured files in `item_config.txt` were scanned on startup.
- **Item shows up on every slot (ignoring `item_config.txt`)**: Make sure the source item mod folder is **disabled** in ARCropolis / your mod manager.
- **Custom model loads with broken/missing textures**: The mod likely uses custom-named `.nutexb` files; follow the `new-dir-files` helper setup above.

---

## Credits

- **Skyline** & **cargo-skyline** -- [Skyline](https://github.com/skyline-dev/skyline)
- **ARCropolis** & `arcropolis_api` -- [ARCropolis]([https://github.com/skyline-dev/skyline](https://github.com/Raytwo/ARCropolis)) 
- **smash-rs** -- [Smash-rs]([https://github.com/skyline-dev/skyline](https://github.com/WuBoytH/smash-rs))

---

## License

Copyright (c) 2026 <8455MB>. All Rights Reserved. See [LICENSE](LICENSE) for details.








