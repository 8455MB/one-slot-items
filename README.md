## ONE-SLOT-ITEMS + RANDOM

[![SSBU](https://img.shields.io/badge/SSBU-13.0.5-blue)](https://github.com/8455MB/one-slot-items)
[![ARCropolis](https://img.shields.io/badge/Requires-ARCropolis-orange)](https://github.com/Raytwo/ARCropolis)
[![Release](https://img.shields.io/badge/Release-v4.0.0-brightgreen)](https://github.com/8455MB/one-slot-items/releases)
[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-Support-yellow?logo=buy-me-a-coffee&logoColor=black)](https://buymeacoffee.com/8455mb)

A Skyline plugin for **Super Smash Bros. Ultimate (v13.0.5)** using **ARCropolis** that enables **one-slot fighter items** across costume slots **`c00`–`c255`** and **per-match randomized global items** (such as `pokeball`, `masterball`, and other neutral items).

## Features

- **Zero-Config Auto-Discovery:** Automatically detects enabled mods with `item/<key>/.../c01`–`c255` folders without requiring a config file.
- **Extra Costume Slots (`c00`–`c255`):** Supports both base slots (`c00`–`c07`) and ARCropolis extra slots (`c08`–`c255`).
- **Global Random Items per Match:** Neutral items (like `pokeball` and `masterball`) automatically enter a per-match roulette. All files for a chosen variant load coherently during the match, and a new roll happens each match.
- **Multi-Slot & Multi-Mod Support:** Combine multiple variants inside one mod (`c01`, `c02`, `c03`, …) or across separate mods that all use `c01`—they all enter the pool without colliding.
- **Single-Folder or Separate-Folder Setup:** Place `item/` directly inside your fighter skin mod folder, or keep items in a separate mod folder.
- **Mirror & Random Fighter Support:** Handles mirror matches and Random character item selection.
- **Compatible with `config.json` / `new-dir-files` Mods:** Reads item files directly from the SD card, so you do **not** need to register `c01`–`c255` item paths in ARCropolis `config.json`.
- **Lightweight Release Builds:** Debug logging is gated behind a Cargo feature flag and completely stripped from release builds.

## Requirements

- Atmosphere & Skyline
- [ARCropolis](https://github.com/Raytwo/ARCropolis)
- Super Smash Bros. Ultimate **v13.0.5**

## Installation

1. Download `one-slot-items.nro` from the [Releases](https://github.com/8455MB/one-slot-items/releases) page.
2. Copy it to:
   ```text
   sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/one-slot-items.nro
   ```
3. Launch the game. No configuration file is required for standard auto-discovered mods.

## Mod Folder Structure

### 1. Fighter Items (Base & Extra Slots `c00`–`c255`)

You can place the `item/` folder directly inside the fighter skin mod folder.

Example:

```text
sd:/ultimate/mods/Link - C08 - Hero of the Wild Set/
├── fighter/
│   └── link/
│       └── model/body/c08/...
└── item/
    └── linkbomb/
        └── model/body/c08/...
```

Separate item mod folders containing `item/<item_key>/.../cXX/` are also supported. Unoverridden items and unmodded costume slots automatically remain vanilla.


### 2. Global / Neutral Items (Randomized per Match)

Leave **`c00`** free for the original vanilla item, and place custom variants starting at **`c01`**.

Example:

```text
sd:/ultimate/mods/ITEMS - Pokeballs/
└── item/
    ├── pokeball/
    │   └── model/body/
    │       ├── c01/   # Custom variant 1
    │       ├── c02/   # Custom variant 2
    │       ├── c03/   # Custom variant 3
    │       └── c04/   # Custom variant 4
    └── masterball/
        └── model/body/
            └── c01/   # Custom variant 1
```

You can also distribute each variant in its own separate mod folder using `c01`; all enabled mods for that item are merged into the same random pool automatically.

> **Note:** The roulette only selects from the variants you add. To include the vanilla appearance inside the random pool as well, place a copy of the vanilla files in another slot (e.g. `c05`) or explicitly declare `c00` in `item_config.txt`.


## Optional Configuration (`item_config.txt`)

Auto-discovery handles most setups automatically. If you want explicit rules—such as binding an item to a specific `c00` slot, linking a fighter skin folder by name, or forcing a global item entry—create:

```text
sd:/ultimate/one-slot-items/item_config.txt
```

Format (**comma-separated**):

```text
item_key,item_mod_folder,slot[,fighter|*,[skin_mod_folder]]
```

- `item_key`: Folder name under `item/` (e.g. `linkbomb`, `pokeball`).
- `item_mod_folder`: Mod folder name inside `sd:/ultimate/mods/`.
- `slot`: Costume slot from `c00` to `c255`.
- `fighter` *(optional)*: Fighter codename (e.g. `link`), or `*` / `global` for a global randomized item.
- `skin_mod_folder` *(optional)*: Restrict the rule to a specific fighter skin mod folder.

Examples:

```text
# Specific fighter item on slot c08
linkbomb,Link - C08 - Hero of the Wild Set,c08,link

# Fighter item tied to a specific skin mod folder
linkbomb,Link Bomb Pack,c01,link,Link - C01 - Custom Tunic

# Global randomized item (including vanilla c00 in the pool)
pokeball,ITEMS - Pokeballs,c00,*
pokeball,ITEMS - Pokeballs,c01,*
pokeball,ITEMS - Pokeballs,c02,global
```

Lines starting with `#` and blank lines are ignored.

## Building from Source

Requires Rust with [`cargo-skyline`](https://github.com/jam1garner/cargo-skyline).

Standard release build (no debug log overhead):

```bash
cargo skyline build --release
```

Debug build (writes diagnostics to `sd:/ultimate/one-slot-items/debug.log`):

```bash
cargo skyline build --release --features debug-log
```

## Notes & Troubleshooting

- **Do not** add `c01`–`c255` item paths to ARCropolis `config.json`; the plugin redirects and loads them directly from SD.
- If a fighter item mod doesn't appear in-game, verify the folder path matches `item/<item_key>/.../cXX/` and matches the fighter's selected costume slot.
- When reporting an issue, attach `sd:/ultimate/one-slot-items/debug.log` generated with a `--features debug-log` build.

## License

License — See [LICENSE](LICENSE) for details.
