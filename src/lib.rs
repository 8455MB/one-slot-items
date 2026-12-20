// Copyright (c) 2026 <8455MB>. All Rights Reserved.

#![feature(proc_macro_hygiene)]

use std::collections::HashMap;
use std::convert::TryFrom;
use std::fs;
use std::io::Read;
use std::path::PathBuf;

#[cfg(feature = "debug-log")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "debug-log")]
use std::sync::Mutex;

use arcropolis_api::*;
use smash::app::fighter;
use smash::app::{
    BattleObjectModuleAccessor, FighterManager, WorkId, WorkKind, WorkType,
};

pub(crate) const MODS_ROOT: &str = "sd:/ultimate/mods/";
pub(crate) const ARCROPOLIS_ROOT: &str = "sd:/ultimate/arcropolis/";
pub(crate) const CONFIG_PATH: &str = "sd:/ultimate/one-slot-items/item_config.txt";

#[cfg(feature = "debug-log")]
const OI_DIR: &str = "sd:/ultimate/one-slot-items";
#[cfg(feature = "debug-log")]
const LOG_PATH: &str = "sd:/ultimate/one-slot-items/debug.log";

#[cfg(feature = "debug-log")]
pub(crate) fn reset_log() {
    let _ = fs::create_dir_all(OI_DIR);
    let _ = fs::remove_file(LOG_PATH);
}

#[cfg(feature = "debug-log")]
pub(crate) fn write_log(args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    println!("[OI] {}", args);
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_PATH)
    {
        let _ = writeln!(f, "[OI] {}", args);
    }
}

#[cfg(feature = "debug-log")]
macro_rules! oi_log {
    ($($arg:tt)*) => {
        crate::write_log(format_args!($($arg)*))
    };
}

#[cfg(not(feature = "debug-log"))]
macro_rules! oi_log {
    ($($arg:tt)*) => {
        ()
    };
}

// ============================================================================
// Fighter catalog, 256-bit slot mask & precomputed probe hashes
// ============================================================================

mod fighters {
    use arcropolis_api::{hash40, Hash40};

    pub(crate) const MAX_FIGHTER_KINDS: usize = 128;

    #[derive(Copy, Clone, Eq, PartialEq, Default)]
    pub(crate) struct SlotMask([u64; 4]);

    impl SlotMask {
        pub const EMPTY: SlotMask = SlotMask([0; 4]);

        #[inline]
        pub fn set(&mut self, slot: u8) {
            self.0[(slot as usize) >> 6] |= 1u64 << (slot & 63);
        }

        #[inline]
        pub fn contains(self, slot: u8) -> bool {
            (self.0[(slot as usize) >> 6] & (1u64 << (slot & 63))) != 0
        }

        #[inline]
        pub fn is_empty(self) -> bool {
            self.0 == [0; 4]
        }

        #[inline]
        pub fn count_ones(self) -> u32 {
            self.0[0].count_ones()
                + self.0[1].count_ones()
                + self.0[2].count_ones()
                + self.0[3].count_ones()
        }

        #[inline]
        pub fn first_set(self) -> Option<u8> {
            for (i, &w) in self.0.iter().enumerate() {
                if w != 0 {
                    return Some((i as u8) * 64 + w.trailing_zeros() as u8);
                }
            }
            None
        }

        pub fn nth_set(self, mut target_idx: u32) -> u8 {
            for (i, &w) in self.0.iter().enumerate() {
                let ones = w.count_ones();
                if target_idx < ones {
                    let mut cur = w;
                    while target_idx > 0 {
                        cur &= cur - 1;
                        target_idx -= 1;
                    }
                    return (i as u8) * 64 + cur.trailing_zeros() as u8;
                }
                target_idx -= ones;
            }
            self.first_set().unwrap_or(0)
        }

        pub fn iter(self) -> SlotMaskIter {
            SlotMaskIter {
                words: self.0,
                word_idx: 0,
            }
        }
    }

    pub(crate) struct SlotMaskIter {
        words: [u64; 4],
        word_idx: usize,
    }

    impl Iterator for SlotMaskIter {
        type Item = u8;

        fn next(&mut self) -> Option<u8> {
            while self.word_idx < 4 {
                let w = self.words[self.word_idx];
                if w != 0 {
                    let bit = w.trailing_zeros() as u8;
                    self.words[self.word_idx] = w & (w - 1);
                    return Some((self.word_idx as u8) * 64 + bit);
                }
                self.word_idx += 1;
            }
            None
        }
    }

    #[derive(Copy, Clone, Eq, PartialEq)]
    pub(crate) struct FighterSpec {
        pub codename: &'static str,
        pub ui_codename: Option<&'static str>,
        pub kind: i32,
    }

    const fn fspec(codename: &'static str, kind: i32) -> FighterSpec {
        FighterSpec {
            codename,
            ui_codename: None,
            kind,
        }
    }

    const fn fspec_ui(codename: &'static str, ui_codename: &'static str, kind: i32) -> FighterSpec {
        FighterSpec {
            codename,
            ui_codename: Some(ui_codename),
            kind,
        }
    }

    pub(crate) static FIGHTERS: &[FighterSpec] = &[
        fspec("mario", 0x00),
        fspec("donkey", 0x01),
        fspec("link", 0x02),
        fspec("samus", 0x03),
        fspec("samusd", 0x04),
        fspec("yoshi", 0x05),
        fspec("kirby", 0x06),
        fspec("fox", 0x07),
        fspec("pikachu", 0x08),
        fspec("luigi", 0x09),
        fspec("ness", 0x0A),
        fspec("captain", 0x0B),
        fspec("purin", 0x0C),
        fspec("peach", 0x0D),
        fspec("daisy", 0x0E),
        fspec("koopa", 0x0F),
        fspec("sheik", 0x10),
        fspec("zelda", 0x11),
        fspec("mariod", 0x12),
        fspec("pichu", 0x13),
        fspec("falco", 0x14),
        fspec("marth", 0x15),
        fspec("lucina", 0x16),
        fspec("younglink", 0x17),
        fspec("ganon", 0x18),
        fspec("mewtwo", 0x19),
        fspec("roy", 0x1A),
        fspec("chrom", 0x1B),
        fspec("gamewatch", 0x1C),
        fspec("metaknight", 0x1D),
        fspec("pit", 0x1E),
        fspec("pitb", 0x1F),
        fspec("szerosuit", 0x20),
        fspec("wario", 0x21),
        fspec("snake", 0x22),
        fspec("ike", 0x23),
        fspec_ui("pzenigame", "ptrainer", 0x24),
        fspec_ui("pfushigisou", "ptrainer", 0x25),
        fspec_ui("plizardon", "ptrainer", 0x26),
        fspec("diddy", 0x27),
        fspec("lucas", 0x28),
        fspec("sonic", 0x29),
        fspec("dedede", 0x2A),
        fspec("pikmin", 0x2B),
        fspec("lucario", 0x2C),
        fspec("robot", 0x2D),
        fspec("toonlink", 0x2E),
        fspec("wolf", 0x2F),
        fspec("murabito", 0x30),
        fspec("rockman", 0x31),
        fspec("wiifit", 0x32),
        fspec("rosetta", 0x33),
        fspec("littlemac", 0x34),
        fspec("gekkouga", 0x35),
        fspec("palutena", 0x36),
        fspec("pacman", 0x37),
        fspec("reflet", 0x38),
        fspec("shulk", 0x39),
        fspec("koopajr", 0x3A),
        fspec("duckhunt", 0x3B),
        fspec("ryu", 0x3C),
        fspec("ken", 0x3D),
        fspec("cloud", 0x3E),
        fspec("kamui", 0x3F),
        fspec("bayonetta", 0x40),
        fspec("inkling", 0x41),
        fspec("ridley", 0x42),
        fspec("simon", 0x43),
        fspec("richter", 0x44),
        fspec("krool", 0x45),
        fspec("shizue", 0x46),
        fspec("gaogaen", 0x47),
        fspec("miifighter", 0x48),
        fspec("miiswordsman", 0x49),
        fspec("miigunner", 0x4A),
        fspec_ui("popo", "ice_climber", 0x4B),
        fspec_ui("nana", "ice_climber", 0x4C),
        fspec("packun", 0x51),
        fspec("jack", 0x52),
        fspec("brave", 0x53),
        fspec("buddy", 0x54),
        fspec("dolly", 0x55),
        fspec("master", 0x56),
        fspec("tantan", 0x57),
        fspec("pickel", 0x58),
        fspec("edge", 0x59),
        fspec_ui("eflame", "element", 0x5A),
        fspec_ui("elight", "element", 0x5B),
        fspec("demon", 0x5C),
        fspec("trail", 0x5D),
    ];

    pub(crate) struct ExtraSlotProbe {
        pub slot: u8,
        pub body: [Hash40; 3],
        pub chara3: Hash40,
        pub chara3_alt: Option<Hash40>,
        pub chara4: Hash40,
        pub chara4_alt: Option<Hash40>,
    }

    pub(crate) struct ProbeHashes {
        pub body: [[Hash40; 3]; 8],
        pub chara3: [Hash40; 8],
        pub chara3_alt: Option<[Hash40; 8]>,
        pub chara4: [Hash40; 8],
        pub chara4_alt: Option<[Hash40; 8]>,
        pub extra: Vec<ExtraSlotProbe>,
    }

    fn make_body_hashes(codename: &str, slot: u8) -> [Hash40; 3] {
        [
            hash40(&format!("fighter/{}/model/body/c{:02}/model.numdlb", codename, slot)),
            hash40(&format!("fighter/{}/model/body/c{:02}/model.numatb", codename, slot)),
            hash40(&format!("fighter/{}/model/body/c{:02}/model.nusktb", codename, slot)),
        ]
    }

    fn make_ui_hash(prefix: &str, codename: &str, slot: u8) -> Hash40 {
        hash40(&format!(
            "ui/replace/chara/{}/{}_{}_{:02}.bntx",
            prefix, prefix, codename, slot
        ))
    }

    fn make_ui_hashes(prefix: &str, codename: &str) -> [Hash40; 8] {
        [
            make_ui_hash(prefix, codename, 0),
            make_ui_hash(prefix, codename, 1),
            make_ui_hash(prefix, codename, 2),
            make_ui_hash(prefix, codename, 3),
            make_ui_hash(prefix, codename, 4),
            make_ui_hash(prefix, codename, 5),
            make_ui_hash(prefix, codename, 6),
            make_ui_hash(prefix, codename, 7),
        ]
    }

    pub(crate) fn build_probe_hashes(spec: FighterSpec, extra_slots: &[u8]) -> ProbeHashes {
        let extra = extra_slots
            .iter()
            .copied()
            .map(|slot| ExtraSlotProbe {
                slot,
                body: make_body_hashes(spec.codename, slot),
                chara3: make_ui_hash("chara_3", spec.codename, slot),
                chara3_alt: spec
                    .ui_codename
                    .map(|alt| make_ui_hash("chara_3", alt, slot)),
                chara4: make_ui_hash("chara_4", spec.codename, slot),
                chara4_alt: spec
                    .ui_codename
                    .map(|alt| make_ui_hash("chara_4", alt, slot)),
            })
            .collect();

        ProbeHashes {
            body: [
                make_body_hashes(spec.codename, 0),
                make_body_hashes(spec.codename, 1),
                make_body_hashes(spec.codename, 2),
                make_body_hashes(spec.codename, 3),
                make_body_hashes(spec.codename, 4),
                make_body_hashes(spec.codename, 5),
                make_body_hashes(spec.codename, 6),
                make_body_hashes(spec.codename, 7),
            ],
            chara3: make_ui_hashes("chara_3", spec.codename),
            chara3_alt: spec.ui_codename.map(|alt| make_ui_hashes("chara_3", alt)),
            chara4: make_ui_hashes("chara_4", spec.codename),
            chara4_alt: spec.ui_codename.map(|alt| make_ui_hashes("chara_4", alt)),
            extra,
        }
    }

    fn normalize_fighter_alias(name: &str) -> String {
        let clean: String = name
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();

        match clean.as_str() {
            "donkeykong" | "dk" => "donkey".to_string(),
            "darksamus" => "samusd".to_string(),
            "captainfalcon" => "captain".to_string(),
            "jigglypuff" => "purin".to_string(),
            "bowser" => "koopa".to_string(),
            "drmario" => "mariod".to_string(),
            "ganondorf" => "ganon".to_string(),
            "mrgameandwatch" | "mrgamewatch" | "gw" => "gamewatch".to_string(),
            "darkpit" => "pitb".to_string(),
            "zerosuitsamus" | "zss" => "szerosuit".to_string(),
            "squirtle" => "pzenigame".to_string(),
            "ivysaur" => "pfushigisou".to_string(),
            "charizard" => "plizardon".to_string(),
            "pokemontrainer" | "ptrainer" => "pzenigame".to_string(),
            "diddykong" => "diddy".to_string(),
            "kingdedede" => "dedede".to_string(),
            "olimar" | "alph" => "pikmin".to_string(),
            "rob" => "robot".to_string(),
            "villager" => "murabito".to_string(),
            "megaman" => "rockman".to_string(),
            "wiifittrainer" => "wiifit".to_string(),
            "rosalina" | "rosalinaandluma" => "rosetta".to_string(),
            "greninja" => "gekkouga".to_string(),
            "robin" => "reflet".to_string(),
            "bowserjr" => "koopajr".to_string(),
            "corrin" => "kamui".to_string(),
            "kingkrool" => "krool".to_string(),
            "isabelle" => "shizue".to_string(),
            "incineroar" => "gaogaen".to_string(),
            "miibrawler" => "miifighter".to_string(),
            "miiswordfighter" => "miiswordsman".to_string(),
            "iceclimbers" | "iceclimber" => "popo".to_string(),
            "piranhaplant" | "plant" => "packun".to_string(),
            "joker" => "jack".to_string(),
            "hero" => "brave".to_string(),
            "banjo" | "banjoandkazooie" | "banjokazooie" => "buddy".to_string(),
            "terry" => "dolly".to_string(),
            "byleth" => "master".to_string(),
            "minmin" => "tantan".to_string(),
            "steve" | "alex" | "zombie" | "enderman" => "pickel".to_string(),
            "sephiroth" => "edge".to_string(),
            "pyra" => "eflame".to_string(),
            "mythra" => "elight".to_string(),
            "kazuya" => "demon".to_string(),
            "sora" => "trail".to_string(),
            _ => clean,
        }
    }

    pub(crate) fn find_fighter_by_name(name: &str) -> Option<FighterSpec> {
        let target = normalize_fighter_alias(name);
        FIGHTERS.iter().copied().find(|f| f.codename == target)
    }

    pub(crate) fn fighter_for_item_key(key: &str) -> Option<FighterSpec> {
        let k = key.trim().to_ascii_lowercase();
        let codename = match k.as_str() {
            "pacmanapple"
            | "pacmanbell"
            | "pacmanboss"
            | "pacmancherry"
            | "pacmankey"
            | "pacmanmelon"
            | "pacmanorange"
            | "pacmanstrawberry"
            | "poweresa" => "pacman",
            "mechakoopa" => "koopajr",
            "banana" | "diddypeanuts" => "diddy",
            "linkbomb" | "linkarrow" => "link",
            "younglinkbomb" => "younglink",
            "toonlinkbomb" => "toonlink",
            "peachdaikon" | "finalpeach" => "peach",
            "daisydaikon" | "finaldaisy" => "daisy",
            "robotgyro" => "robot",
            "wariobike" | "wariobikea" | "wariobikeb" | "wariobikec" | "wariobiked" | "wariobikee" => {
                "wario"
            }
            "book" | "thundersword" => "reflet",
            "metalblade" => "rockman",
            "wiifitball" => "wiifit",
            "murabitofruit" | "log" | "wood" | "doll" => "murabito",
            "kroolcrown" => "krool",
            "snakegrenade" | "snakecbox" => "snake",
            "simonholywater" => "simon",
            "richterholywater" => "richter",
            "buddybomb" => "buddy",
            "pickelobject" | "pickelbomb" => "pickel",
            _ => return None,
        };
        find_fighter_by_name(codename)
    }

    #[cfg(feature = "debug-log")]
    pub(crate) fn format_mask(mask: SlotMask) -> String {
        let names: Vec<String> = mask.iter().map(|c| format!("c{:02}", c)).collect();
        format!("[{}]", names.join(","))
    }
}

// ============================================================================
// Ditto & global item random match state (coherent per match)
// ============================================================================

mod ditto {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::fighters::{FighterSpec, SlotMask};

    #[cfg(feature = "debug-log")]
    use super::fighters::format_mask;

    const PRELOAD_CACHE_MS: u128 = 4_000;

    struct DittoMatchCache {
        slots_mask: SlotMask,
        chosen_costume: u8,
        rolled_at_ms: u128,
        saw_in_match: bool,
    }

    struct GlobalMatchCache {
        candidates_hash: u64,
        chosen: (u8, u16),
        rolled_at_ms: u128,
        saw_in_match: bool,
    }

    struct RandomState {
        rng_state: u64,
        per_fighter: HashMap<i32, DittoMatchCache>,
        per_global: HashMap<u32, GlobalMatchCache>,
    }

    impl RandomState {
        fn next_random(&mut self) -> u64 {
            if self.rng_state == 0 {
                let nanos = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or(0x9E3779B97F4A7C15);
                let mut z = nanos.wrapping_add(0x9E3779B97F4A7C15);
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
                self.rng_state = z ^ (z >> 31);
                if self.rng_state == 0 {
                    self.rng_state = 0xDEADBEEFCAFEBABE;
                }
            }
            let mut x = self.rng_state;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.rng_state = x;
            x.wrapping_mul(0x2545F4914F6CDD1D)
        }
    }

    static RANDOM_STATE: Mutex<Option<RandomState>> = Mutex::new(None);

    fn now_millis() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    }

    fn hash_candidates(candidates: &[(u8, u16)]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &(costume, mod_id) in candidates {
            let v = ((costume as u64) << 16) | (mod_id as u64);
            h ^= v;
            h = h.wrapping_mul(0x0100_0000_01B3);
        }
        h
    }

    pub(crate) fn pick_ditto_slot_cached(
        spec: FighterSpec,
        loaded_mask: SlotMask,
        modded_mask: SlotMask,
        in_match: bool,
    ) -> u8 {
        let now_ms = now_millis();
        let Ok(mut guard) = RANDOM_STATE.lock() else {
            return modded_mask.first_set().unwrap_or(0);
        };
        let state = guard.get_or_insert_with(|| RandomState {
            rng_state: 0,
            per_fighter: HashMap::new(),
            per_global: HashMap::new(),
        });

        if let Some(entry) = state.per_fighter.get_mut(&spec.kind) {
            let same_slots = entry.slots_mask == loaded_mask;
            let still_valid = modded_mask.contains(entry.chosen_costume);
            let within_preload = !entry.saw_in_match
                && now_ms.saturating_sub(entry.rolled_at_ms) < PRELOAD_CACHE_MS;

            if same_slots && still_valid && (in_match || within_preload) {
                if in_match {
                    entry.saw_in_match = true;
                }
                return entry.chosen_costume;
            }
        }

        let count = modded_mask.count_ones();
        let idx = (state.next_random() % count as u64) as u32;
        let winner = modded_mask.nth_set(idx);

        state.per_fighter.insert(
            spec.kind,
            DittoMatchCache {
                slots_mask: loaded_mask,
                chosen_costume: winner,
                rolled_at_ms: now_ms,
                saw_in_match: in_match,
            },
        );

        oi_log!(
            "DITTO [{}]: loaded={} modded={} -> RANDOM WINNER: c{:02}",
            spec.codename,
            format_mask(loaded_mask),
            format_mask(modded_mask),
            winner
        );

        winner
    }

    pub(crate) fn pick_global_variant_cached(
        global_id: u32,
        candidates: &[(u8, u16)],
        in_match: bool,
        _key_label: &str,
    ) -> (u8, u16) {
        let now_ms = now_millis();
        let c_hash = hash_candidates(candidates);
        let Ok(mut guard) = RANDOM_STATE.lock() else {
            return candidates[0];
        };
        let state = guard.get_or_insert_with(|| RandomState {
            rng_state: 0,
            per_fighter: HashMap::new(),
            per_global: HashMap::new(),
        });

        if let Some(entry) = state.per_global.get_mut(&global_id) {
            let same_set = entry.candidates_hash == c_hash;
            let still_valid = candidates.contains(&entry.chosen);
            let within_preload = !entry.saw_in_match
                && now_ms.saturating_sub(entry.rolled_at_ms) < PRELOAD_CACHE_MS;

            if same_set && still_valid && (in_match || within_preload) {
                if in_match {
                    entry.saw_in_match = true;
                }
                return entry.chosen;
            }
        }

        let idx = (state.next_random() % candidates.len() as u64) as usize;
        let winner = candidates[idx];

        state.per_global.insert(
            global_id,
            GlobalMatchCache {
                candidates_hash: c_hash,
                chosen: winner,
                rolled_at_ms: now_ms,
                saw_in_match: in_match,
            },
        );

        oi_log!(
            "GLOBAL RANDOM [{}]: {} active variants -> WINNER: c{:02} (mod #{})",
            _key_label,
            candidates.len(),
            winner.0,
            winner.1
        );

        winner
    }
}

// ============================================================================
// Configuration, auto-discovery & skin mod resolution
// ============================================================================

mod config {
    use std::collections::{HashMap, HashSet};
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    use arcropolis_api::{get_api_version, hash40, is_mod_enabled};
    use walkdir::WalkDir;

    use super::fighters::{fighter_for_item_key, find_fighter_by_name, FighterSpec};
    use super::{
        variant_table_mut, HashEntry, ItemOwner, ItemVariant, ARCROPOLIS_ROOT, CONFIG_PATH,
        MODS_ROOT,
    };

    pub(crate) struct InitIds {
        global_map: HashMap<String, u32>,
        pub global_keys: Vec<String>,
        mod_map: HashMap<String, u16>,
    }

    impl InitIds {
        pub fn new() -> Self {
            Self {
                global_map: HashMap::new(),
                global_keys: Vec::new(),
                mod_map: HashMap::new(),
            }
        }

        pub fn intern_global(&mut self, key: &str) -> u32 {
            let norm = key.trim().to_ascii_lowercase();
            if let Some(&id) = self.global_map.get(&norm) {
                return id;
            }
            let id = self.global_keys.len() as u32;
            self.global_keys.push(norm.clone());
            self.global_map.insert(norm, id);
            id
        }

        pub fn intern_mod(&mut self, mod_name: &str) -> u16 {
            if let Some(&id) = self.mod_map.get(mod_name) {
                return id;
            }
            let id = self.mod_map.len().min(u16::MAX as usize) as u16;
            self.mod_map.insert(mod_name.to_string(), id);
            id
        }
    }

    pub(crate) struct ConfigEntry {
        pub key: String,
        pub mod_name: String,
        pub mod_id: u16,
        pub costume: u8,
        pub owner: ItemOwner,
        pub skin_mod: Option<String>,
    }

    struct SkinResolver {
        workspace_hashes: Option<HashSet<u64>>,
        cache: HashMap<String, bool>,
    }

    static SKIN_RESOLVER: Mutex<Option<SkinResolver>> = Mutex::new(None);

    fn find_file_named(root: &str, name: &str) -> Option<PathBuf> {
        if !Path::new(root).exists() {
            return None;
        }
        for entry in WalkDir::new(root) {
            let Ok(e) = entry else { continue };
            if e.path().is_file() && e.file_name().to_string_lossy() == name {
                return Some(e.path().to_path_buf());
            }
        }
        None
    }

    fn lookup_workspace_value(content: &str, key: &str) -> Option<String> {
        let pat = format!("\"{}\"", key);
        let idx = content.find(&pat)?;
        let rest = &content[idx + pat.len()..];
        let colon = rest.find(':')?;
        let rest2 = rest[colon + 1..].trim_start();
        if !rest2.starts_with('"') {
            return None;
        }
        let end = rest2[1..].find('"')?;
        Some(rest2[1..1 + end].to_string())
    }

    fn parse_hash_array(content: &str) -> Vec<u64> {
        content
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .filter_map(|t| t.trim().trim_end_matches(',').parse::<u64>().ok())
            .collect()
    }

    fn load_workspace_enabled_hashes() -> Option<HashSet<u64>> {
        let ws_active_path = find_file_named(ARCROPOLIS_ROOT, "workspace")?;
        let ws_dir = ws_active_path.parent()?;
        let ws_name = fs::read_to_string(&ws_active_path).ok()?.trim().to_string();

        let mut list_file = ws_name.clone();
        let ws_list_path = ws_dir.join("workspace_list");
        let list_content_opt = if ws_list_path.exists() {
            fs::read_to_string(&ws_list_path).ok()
        } else {
            find_file_named(ARCROPOLIS_ROOT, "workspace_list")
                .and_then(|p| fs::read_to_string(p).ok())
        };
        if let Some(list_content) = list_content_opt {
            if let Some(v) = lookup_workspace_value(&list_content, &ws_name) {
                list_file = v;
            }
        }

        let list_path = if ws_dir.join(&list_file).exists() {
            ws_dir.join(&list_file)
        } else {
            find_file_named(ARCROPOLIS_ROOT, &list_file)?
        };

        let raw = fs::read_to_string(&list_path).ok()?;
        let hashes: HashSet<u64> = parse_hash_array(&raw).into_iter().collect();
        oi_log!(
            "SKIN WORKSPACE: '{}' ({}) loaded ({} hashes)",
            ws_name,
            list_path.display(),
            hashes.len()
        );
        Some(hashes)
    }

    fn skin_hash_candidates(skin_mod: &str) -> Vec<(String, u64)> {
        let clean = skin_mod.trim().trim_end_matches(&['/', '\\'][..]);
        let name_only = clean.strip_prefix(MODS_ROOT).unwrap_or(clean);

        let raw = [
            format!("sd:/ultimate/mods/{}", name_only),
            format!("ultimate/mods/{}", name_only),
            format!("mods/{}", name_only),
            name_only.to_string(),
            format!("sd:/ultimate/mods/{}/", name_only),
            format!("ultimate/mods/{}/", name_only),
            format!("mods/{}/", name_only),
        ];

        let mut out = Vec::with_capacity(raw.len() * 2);
        for s in raw.iter() {
            let lower = s.to_ascii_lowercase();
            out.push((s.clone(), hash40(s).as_u64()));
            if lower != *s {
                out.push((lower.clone(), hash40(&lower).as_u64()));
            }
        }
        out
    }

    pub(crate) fn is_skin_mod_enabled(skin_mod: &str) -> bool {
        let Ok(mut guard) = SKIN_RESOLVER.lock() else {
            return false;
        };

        let resolver = guard.get_or_insert_with(|| SkinResolver {
            workspace_hashes: load_workspace_enabled_hashes(),
            cache: HashMap::new(),
        });

        if let Some(&cached) = resolver.cache.get(skin_mod) {
            return cached;
        }

        let candidates = skin_hash_candidates(skin_mod);
        let ver = get_api_version();
        let api_ok = ver.major > 1 || (ver.major == 1 && ver.minor >= 8);

        if api_ok {
            for (cand, _h) in &candidates {
                if is_mod_enabled(hash40(cand)) {
                    oi_log!(
                        "MOD ENABLED: '{}' via is_mod_enabled('{}') ({:#x})",
                        skin_mod,
                        cand,
                        _h
                    );
                    resolver.cache.insert(skin_mod.to_string(), true);
                    return true;
                }
            }
        }

        if let Some(ref ws_hashes) = resolver.workspace_hashes {
            for (_cand, h) in &candidates {
                if ws_hashes.contains(h) {
                    oi_log!(
                        "MOD ENABLED: '{}' via workspace('{}') ({})",
                        skin_mod,
                        _cand,
                        h
                    );
                    resolver.cache.insert(skin_mod.to_string(), true);
                    return true;
                }
            }
        }

        resolver.cache.insert(skin_mod.to_string(), false);
        false
    }

    /// Parses costume slots `c00`–`c99` and `c100`–`c255`.
    fn parse_slot(txt: &str) -> Option<u8> {
        let s = txt.trim();
        let digits = s.strip_prefix('c')?;
        if !(2..=3).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let val = digits.parse::<u8>().ok()?;
        if digits.len() == 3 && val < 100 {
            return None;
        }
        Some(val)
    }

    fn is_global_owner_token(txt: &str) -> bool {
        let s = txt.trim();
        s == "*" || s.eq_ignore_ascii_case("global")
    }

    pub(crate) fn load_config(ids: &mut InitIds) -> Vec<ConfigEntry> {
        let content = match fs::read_to_string(CONFIG_PATH) {
            Ok(c) => c,
            Err(e) => {
                if e.kind() == ErrorKind::NotFound {
                    oi_log!("CONFIG: {} not found, using auto-discovery only", CONFIG_PATH);
                } else {
                    oi_log!("CONFIG WARN: failed reading {}: {}", CONFIG_PATH, e);
                }
                return Vec::new();
            }
        };

        let mut out = Vec::new();
        for (lineno, raw) in content.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(|p| p.trim()).collect();
            if !(3..=5).contains(&parts.len()) {
                oi_log!(
                    "CONFIG WARN: line {} rejected (format: item_key,item_mod,slot[,fighter|*,[skin_mod]])",
                    lineno + 1
                );
                continue;
            }
            let (key, mod_name, slot_txt) = (parts[0], parts[1], parts[2]);
            if key.is_empty() || mod_name.is_empty() {
                oi_log!("CONFIG WARN: line {} rejected (empty key or mod)", lineno + 1);
                continue;
            }

            let owner = if parts.len() >= 4 && !parts[3].is_empty() {
                if is_global_owner_token(parts[3]) {
                    ItemOwner::Global(ids.intern_global(key))
                } else {
                    match find_fighter_by_name(parts[3]) {
                        Some(f) => ItemOwner::Fighter(f),
                        None => {
                            oi_log!(
                                "CONFIG WARN: line {} rejected (unknown fighter '{}'; use '*' for global random items)",
                                lineno + 1,
                                parts[3]
                            );
                            continue;
                        }
                    }
                }
            } else {
                match fighter_for_item_key(key) {
                    Some(f) => ItemOwner::Fighter(f),
                    None => {
                        oi_log!(
                            "CONFIG WARN: line {} rejected (item '{}' needs explicit 4th fighter field or '*' for global random)",
                            lineno + 1,
                            key
                        );
                        continue;
                    }
                }
            };

            let skin_mod = parts
                .get(4)
                .map(|s| s.trim().trim_end_matches(&['/', '\\'][..]))
                .filter(|s| !s.is_empty())
                .map(|s| s.strip_prefix(MODS_ROOT).unwrap_or(s).to_string());

            match parse_slot(slot_txt) {
                Some(costume) => {
                    let mod_id = ids.intern_mod(mod_name);
                    out.push(ConfigEntry {
                        key: key.to_string(),
                        mod_name: mod_name.to_string(),
                        mod_id,
                        costume,
                        owner,
                        skin_mod,
                    });
                }
                None => oi_log!(
                    "CONFIG WARN: line {} rejected (invalid slot '{}')",
                    lineno + 1,
                    slot_txt
                ),
            }
        }

        oi_log!("CONFIG: {} explicit entries loaded", out.len());
        out
    }

    fn infer_single_fighter_from_mod(mod_dir: &Path) -> Option<FighterSpec> {
        let fighter_dir = mod_dir.join("fighter");
        let entries = fs::read_dir(&fighter_dir).ok()?;
        let mut found: Option<FighterSpec> = None;

        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if let Some(spec) = find_fighter_by_name(&name) {
                if found.is_some() {
                    return None;
                }
                found = Some(spec);
            }
        }
        found
    }

    pub(crate) fn discover_enabled_mods(entries: &mut Vec<ConfigEntry>, ids: &mut InitIds) {
        let ver = get_api_version();
        let can_check_enabled = ver.major > 1 || (ver.major == 1 && ver.minor >= 8);
        if !can_check_enabled {
            let has_ws = SKIN_RESOLVER
                .lock()
                .ok()
                .and_then(|mut g| {
                    let r = g.get_or_insert_with(|| SkinResolver {
                        workspace_hashes: load_workspace_enabled_hashes(),
                        cache: HashMap::new(),
                    });
                    r.workspace_hashes.as_ref().map(|s| !s.is_empty())
                })
                .unwrap_or(false);
            if !has_ws {
                return;
            }
        }

        let Ok(mod_dirs) = fs::read_dir(MODS_ROOT) else {
            return;
        };

        let mut seen: HashSet<(String, String, u8)> = entries
            .iter()
            .map(|e| (e.key.to_ascii_lowercase(), e.mod_name.clone(), e.costume))
            .collect();

        for dir_entry in mod_dirs.flatten() {
            let mod_path = dir_entry.path();
            if !mod_path.is_dir() {
                continue;
            }
            let item_root = mod_path.join("item");
            if !item_root.is_dir() {
                continue;
            }

            let mod_name = dir_entry.file_name().to_string_lossy().to_string();
            if !is_skin_mod_enabled(&mod_name) {
                continue;
            }

            let inferred_fighter = infer_single_fighter_from_mod(&mod_path);
            let Ok(item_keys) = fs::read_dir(&item_root) else {
                continue;
            };

            for key_entry in item_keys.flatten() {
                let key_path = key_entry.path();
                if !key_path.is_dir() {
                    continue;
                }
                let key = key_entry.file_name().to_string_lossy().to_string();

                let mut discovered_slots = HashSet::new();
                for f in WalkDir::new(&key_path).into_iter().flatten() {
                    if !f.path().is_file() {
                        continue;
                    }
                    let Ok(rel) = f.path().strip_prefix(&mod_path) else {
                        continue;
                    };
                    let rel_str = rel.to_string_lossy().replace('\\', "/");
                    if let Some(slot_tok) = slot_of_rel(&rel_str) {
                        if let Some(c) = parse_slot(&slot_tok) {
                            if c >= 1 {
                                discovered_slots.insert(c);
                            }
                        }
                    }
                }

                if discovered_slots.is_empty() {
                    continue;
                }

                let owner = if let Some(f) = fighter_for_item_key(&key).or(inferred_fighter) {
                    ItemOwner::Fighter(f)
                } else {
                    ItemOwner::Global(ids.intern_global(&key))
                };
                let mod_id = ids.intern_mod(&mod_name);

                for costume in discovered_slots {
                    if seen.insert((key.to_ascii_lowercase(), mod_name.clone(), costume)) {
                        #[cfg(feature = "debug-log")]
                        let owner_label = match owner {
                            ItemOwner::Fighter(f) => f.codename.to_string(),
                            ItemOwner::Global(gid) => format!("global#{}", gid),
                        };
                        oi_log!(
                            "AUTO-DISCOVER: item='{}' mod='{}' slot=c{:02} owner={}",
                            key,
                            mod_name,
                            costume,
                            owner_label
                        );
                        entries.push(ConfigEntry {
                            key: key.clone(),
                            mod_name: mod_name.clone(),
                            mod_id,
                            costume,
                            owner,
                            skin_mod: None,
                        });
                    }
                }
            }
        }
    }

    fn slot_of_rel(rel: &str) -> Option<String> {
        let mut parts = rel.split('/').peekable();
        while let Some(seg) = parts.next() {
            if parts.peek().is_none() {
                break;
            }
            if parse_slot(seg).is_some() {
                return Some(seg.to_string());
            }
        }
        None
    }

    fn c00_equivalent(rel: &str, src_slot: &str) -> String {
        let pat = format!("/{}/", src_slot);
        if rel.contains(&pat) {
            rel.replacen(&pat, "/c00/", 1)
        } else {
            rel.replacen(src_slot, "c00", 1)
        }
    }

    pub(crate) fn collect_entry(cfg: &ConfigEntry) {
        let mod_root = Path::new(MODS_ROOT).join(&cfg.mod_name);
        if !mod_root.exists() {
            oi_log!(
                "ENTRY WARN: mod '{}' does not exist under {}",
                cfg.mod_name,
                MODS_ROOT
            );
            return;
        }

        let src_slot = format!("c{:02}", cfg.costume);
        let logical_prefix = format!("item/{}/", cfg.key);
        #[cfg(feature = "debug-log")]
        let mut found = 0usize;

        for entry in WalkDir::new(&mod_root).into_iter().flatten() {
            if !entry.path().is_file() {
                continue;
            }
            let Ok(rel) = entry.path().strip_prefix(&mod_root) else {
                continue;
            };
            let rel_raw = rel.to_string_lossy().replace('\\', "/");

            if !rel_raw.starts_with(&logical_prefix) {
                continue;
            }
            if slot_of_rel(&rel_raw).as_deref() != Some(src_slot.as_str()) {
                continue;
            }

            let c00_path = c00_equivalent(&rel_raw, &src_slot);
            let h40 = hash40(&c00_path);
            let hash = h40.as_u64();

            let Ok(meta) = fs::metadata(entry.path()) else {
                continue;
            };
            let declared_len = meta.len() as usize;

            let table = variant_table_mut();
            let hash_entry = table.entry(hash).or_insert_with(|| HashEntry {
                h40,
                max_len: 0,
                owner: cfg.owner,
                variants: Vec::new(),
                #[cfg(feature = "debug-log")]
                c00_path: c00_path.clone(),
            });

            if declared_len > hash_entry.max_len {
                hash_entry.max_len = declared_len;
            }

            let is_dup = match hash_entry.owner {
                ItemOwner::Fighter(_) => hash_entry
                    .variants
                    .iter()
                    .any(|v| v.costume == cfg.costume && v.skin_mod == cfg.skin_mod),
                ItemOwner::Global(_) => hash_entry.variants.iter().any(|v| {
                    v.costume == cfg.costume
                        && v.mod_id == cfg.mod_id
                        && v.skin_mod == cfg.skin_mod
                }),
            };
            if is_dup {
                continue;
            }

            hash_entry.variants.push(ItemVariant {
                costume: cfg.costume,
                mod_id: cfg.mod_id,
                skin_mod: cfg.skin_mod.clone(),
                path: entry.path().to_path_buf(),
                #[cfg(feature = "debug-log")]
                mod_name: cfg.mod_name.clone(),
            });
            #[cfg(feature = "debug-log")]
            {
                found += 1;
            }

            #[cfg(feature = "debug-log")]
            let owner_label = match cfg.owner {
                ItemOwner::Fighter(f) => f.codename.to_string(),
                ItemOwner::Global(gid) => format!("global#{}", gid),
            };
            oi_log!(
                "VARIANT '{}' '{:#x}' ('{}') c{:02} (mod #{}) skin='{}' -> {} ({} bytes)",
                owner_label,
                hash,
                c00_path,
                cfg.costume,
                cfg.mod_id,
                cfg.skin_mod.as_deref().unwrap_or("*"),
                entry.path().display(),
                declared_len
            );
        }

        #[cfg(feature = "debug-log")]
        if found == 0 {
            oi_log!(
                "ENTRY WARN: '{}' produced no files (mod='{}', slot='{}')",
                cfg.key,
                cfg.mod_name,
                src_slot
            );
        }
    }
}

// ============================================================================
// Core runtime callback & slot/variant resolution
// ============================================================================

use config::{collect_entry, discover_enabled_mods, is_skin_mod_enabled, load_config, InitIds};
use ditto::{pick_ditto_slot_cached, pick_global_variant_cached};
use fighters::{
    build_probe_hashes, ExtraSlotProbe, FighterSpec, ProbeHashes, SlotMask, MAX_FIGHTER_KINDS,
};

#[cfg(feature = "debug-log")]
use fighters::format_mask;

const BATTLE_OBJECT_ID_INVALID: u32 = 0x5000_0000;

#[allow(improper_ctypes)]
extern "C" {
    #[link_name = "_ZN3app16sv_battle_object15module_accessorEj"]
    fn sv_module_accessor(object_id: u32) -> *mut BattleObjectModuleAccessor;

    #[link_name = "_ZN3app7utility8get_kindEPKNS_26BattleObjectModuleAccessorE"]
    fn utility_get_kind(module_accessor: *const BattleObjectModuleAccessor) -> i32;
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) enum ItemOwner {
    Fighter(FighterSpec),
    Global(u32),
}

pub(crate) struct ItemVariant {
    pub costume: u8,
    pub mod_id: u16,
    pub skin_mod: Option<String>,
    pub path: PathBuf,
    #[cfg(feature = "debug-log")]
    pub mod_name: String,
}

pub(crate) struct HashEntry {
    pub h40: Hash40,
    pub max_len: usize,
    pub owner: ItemOwner,
    pub variants: Vec<ItemVariant>,
    #[cfg(feature = "debug-log")]
    pub c00_path: String,
}

struct GlobalVariantInfo {
    costume: u8,
    mod_id: u16,
    skin_mod: Option<String>,
}

struct GlobalItemInfo {
    #[cfg(feature = "debug-log")]
    key: String,
    variants: Vec<GlobalVariantInfo>,
}

static mut VARIANT_TABLE: Option<HashMap<u64, HashEntry>> = None;
static mut PROBE_TABLE: Option<Vec<Option<ProbeHashes>>> = None;
static mut GLOBAL_TABLE: Option<Vec<GlobalItemInfo>> = None;

pub(crate) fn variant_table_mut() -> &'static mut HashMap<u64, HashEntry> {
    unsafe {
        let table = &raw mut VARIANT_TABLE;
        if (*table).is_none() {
            *table = Some(HashMap::new());
        }
        (*table).as_mut().unwrap()
    }
}

pub(crate) fn variant_table() -> Option<&'static HashMap<u64, HashEntry>> {
    unsafe { (*(&raw const VARIANT_TABLE)).as_ref() }
}

fn global_table() -> Option<&'static Vec<GlobalItemInfo>> {
    unsafe { (*(&raw const GLOBAL_TABLE)).as_ref() }
}

fn init_probe_table() {
    let mut table: Vec<Option<ProbeHashes>> = Vec::with_capacity(MAX_FIGHTER_KINDS);
    for _ in 0..MAX_FIGHTER_KINDS {
        table.push(None);
    }

    let mut fighter_map: HashMap<i32, (FighterSpec, SlotMask)> = HashMap::new();
    if let Some(variants) = variant_table() {
        for entry in variants.values() {
            let ItemOwner::Fighter(spec) = entry.owner else {
                continue;
            };
            if spec.kind < 0 || (spec.kind as usize) >= MAX_FIGHTER_KINDS {
                continue;
            }
            let (_, extra_mask) = fighter_map
                .entry(spec.kind)
                .or_insert((spec, SlotMask::EMPTY));
            for v in &entry.variants {
                if v.costume >= 8 {
                    extra_mask.set(v.costume);
                }
            }
        }
    }

    for (kind, (spec, extra_mask)) in fighter_map {
        let extra_slots: Vec<u8> = extra_mask.iter().collect();
        table[kind as usize] = Some(build_probe_hashes(spec, &extra_slots));
    }

    unsafe {
        PROBE_TABLE = Some(table);
    }
}

fn init_global_table(_ids: &InitIds) {
    let mut globals: Vec<GlobalItemInfo> = _ids
        .global_keys
        .iter()
        .map(|_k| GlobalItemInfo {
            #[cfg(feature = "debug-log")]
            key: _k.clone(),
            variants: Vec::new(),
        })
        .collect();

    if let Some(table) = variant_table() {
        for entry in table.values() {
            let ItemOwner::Global(gid) = entry.owner else {
                continue;
            };
            let Some(info) = globals.get_mut(gid as usize) else {
                continue;
            };
            for v in &entry.variants {
                if !info.variants.iter().any(|g| {
                    g.costume == v.costume && g.mod_id == v.mod_id && g.skin_mod == v.skin_mod
                }) {
                    info.variants.push(GlobalVariantInfo {
                        costume: v.costume,
                        mod_id: v.mod_id,
                        skin_mod: v.skin_mod.clone(),
                    });
                }
            }
        }
    }

    for info in &mut globals {
        info.variants.sort_by_key(|v| (v.costume, v.mod_id));
    }

    unsafe {
        GLOBAL_TABLE = Some(globals);
    }
}

fn get_probe_hashes(kind: i32) -> Option<&'static ProbeHashes> {
    if kind < 0 {
        return None;
    }
    let idx = kind as usize;
    if idx >= MAX_FIGHTER_KINDS {
        return None;
    }
    let table: &Vec<Option<ProbeHashes>> = unsafe { (*(&raw const PROBE_TABLE)).as_ref()? };
    table.get(idx)?.as_ref()
}

#[cfg(feature = "debug-log")]
#[derive(Copy, Clone, Eq, PartialEq)]
struct LastProbe {
    chara4: SlotMask,
    chara3: SlotMask,
    body: SlotMask,
}

#[cfg(feature = "debug-log")]
static LAST_PROBE_MASKS: Mutex<Option<HashMap<i32, LastProbe>>> = Mutex::new(None);

#[cfg(feature = "debug-log")]
static CALLBACK_SEQ: AtomicU64 = AtomicU64::new(0);

fn color_work_id() -> WorkId {
    let raw_color_id = ((WorkType::Int as u32) << 0x1C)
        | ((WorkKind::Instance as u32) << 0x18)
        | (0x42 & 0x00FF_FFFF);
    WorkId::try_from(raw_color_id).expect("Invalid COLOR WorkId")
}

fn is_currently_in_match() -> bool {
    FighterManager::instance()
        .map(|fm| fm.entry_count() > 0 && fm.is_ready_go())
        .unwrap_or(false)
}

fn probe_mask<F>(
    primary: &[Hash40; 8],
    alt: Option<&[Hash40; 8]>,
    extra: &[ExtraSlotProbe],
    pick_extra: F,
) -> SlotMask
where
    F: Fn(&ExtraSlotProbe) -> (Hash40, Option<Hash40>),
{
    let mut mask = SlotMask::EMPTY;
    for c in 0..8usize {
        let mut hit = is_file_loaded(primary[c].clone());
        if !hit {
            if let Some(alt_arr) = alt {
                hit = is_file_loaded(alt_arr[c].clone());
            }
        }
        if hit {
            mask.set(c as u8);
        }
    }
    for e in extra {
        let (p, a) = pick_extra(e);
        let mut hit = is_file_loaded(p);
        if !hit {
            if let Some(alt_h) = a {
                hit = is_file_loaded(alt_h);
            }
        }
        if hit {
            mask.set(e.slot);
        }
    }
    mask
}

fn probe_body_mask(body: &[[Hash40; 3]; 8], extra: &[ExtraSlotProbe]) -> SlotMask {
    let mut mask = SlotMask::EMPTY;
    for c in 0..8usize {
        if is_file_loaded(body[c][0].clone())
            || is_file_loaded(body[c][1].clone())
            || is_file_loaded(body[c][2].clone())
        {
            mask.set(c as u8);
        }
    }
    for e in extra {
        if is_file_loaded(e.body[0].clone())
            || is_file_loaded(e.body[1].clone())
            || is_file_loaded(e.body[2].clone())
        {
            mask.set(e.slot);
        }
    }
    mask
}

fn probe_fighter_loaded_slots(spec: FighterSpec) -> SlotMask {
    let Some(probe) = get_probe_hashes(spec.kind) else {
        return SlotMask::EMPTY;
    };

    #[cfg(feature = "debug-log")]
    {
        let chara4_mask = probe_mask(
            &probe.chara4,
            probe.chara4_alt.as_ref(),
            &probe.extra,
            |e| (e.chara4.clone(), e.chara4_alt.clone()),
        );
        let chara3_mask = probe_mask(
            &probe.chara3,
            probe.chara3_alt.as_ref(),
            &probe.extra,
            |e| (e.chara3.clone(), e.chara3_alt.clone()),
        );
        let body_mask = probe_body_mask(&probe.body, &probe.extra);

        let current = LastProbe {
            chara4: chara4_mask,
            chara3: chara3_mask,
            body: body_mask,
        };
        let should_log = LAST_PROBE_MASKS
            .lock()
            .ok()
            .map(|mut guard| {
                let map = guard.get_or_insert_with(HashMap::new);
                if map.get(&spec.kind) != Some(&current) {
                    map.insert(spec.kind, current);
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);

        if should_log {
            oi_log!(
                "PROBE FILE_LOADED [{}]: chara4={} chara3={} body={}",
                spec.codename,
                format_mask(chara4_mask),
                format_mask(chara3_mask),
                format_mask(body_mask),
            );
        }

        if !chara4_mask.is_empty() {
            chara4_mask
        } else if !chara3_mask.is_empty() {
            chara3_mask
        } else {
            body_mask
        }
    }

    #[cfg(not(feature = "debug-log"))]
    {
        let chara4_mask = probe_mask(
            &probe.chara4,
            probe.chara4_alt.as_ref(),
            &probe.extra,
            |e| (e.chara4.clone(), e.chara4_alt.clone()),
        );
        if !chara4_mask.is_empty() {
            return chara4_mask;
        }
        let chara3_mask = probe_mask(
            &probe.chara3,
            probe.chara3_alt.as_ref(),
            &probe.extra,
            |e| (e.chara3.clone(), e.chara3_alt.clone()),
        );
        if !chara3_mask.is_empty() {
            return chara3_mask;
        }
        probe_body_mask(&probe.body, &probe.extra)
    }
}

/// Detects all loaded costume slots (c00–c255) for a fighter as a 256-bit mask.
fn detect_fighter_slots(spec: FighterSpec, color_id: WorkId) -> (SlotMask, bool) {
    let mut in_match = false;
    let mut live_mask = SlotMask::EMPTY;

    if let Some(fm) = FighterManager::instance() {
        let count = fm.entry_count();
        in_match = count > 0 && fm.is_ready_go();
        for entry_no in 0..count {
            let entry_id = fm.get_entry_id(entry_no as i32);
            let object_id = fighter::get_id_from_entry_id(entry_id as i32);
            if object_id == BATTLE_OBJECT_ID_INVALID || !fighter::is_fighter_enabled(object_id) {
                continue;
            }
            let acc = unsafe { sv_module_accessor(object_id) };
            if acc.is_null() {
                continue;
            }
            if unsafe { utility_get_kind(acc) } != spec.kind {
                continue;
            }
            let work = unsafe { (*acc).work() };
            if work.is_virtual() {
                continue;
            }
            let color = work.get_int(color_id);
            if (0..=255).contains(&color) {
                live_mask.set(color as u8);
            }
        }
    }

    if !live_mask.is_empty() {
        return (live_mask, in_match);
    }

    (probe_fighter_loaded_slots(spec), in_match)
}

fn active_modded_slots_mask(kind: i32, candidate_mask: SlotMask) -> SlotMask {
    let Some(table) = variant_table() else {
        return SlotMask::EMPTY;
    };
    let mut out_mask = SlotMask::EMPTY;
    for slot in candidate_mask.iter() {
        let has_active = table.values().any(|entry| {
            matches!(entry.owner, ItemOwner::Fighter(f) if f.kind == kind)
                && entry.variants.iter().any(|v| {
                    v.costume == slot
                        && match v.skin_mod.as_deref() {
                            Some(skin) => is_skin_mod_enabled(skin),
                            None => true,
                        }
                })
        });
        if has_active {
            out_mask.set(slot);
        }
    }
    out_mask
}

fn resolve_item_costume(spec: FighterSpec, color_id: WorkId) -> Option<u8> {
    let (loaded_mask, in_match) = detect_fighter_slots(spec, color_id);
    if loaded_mask.is_empty() {
        return None;
    }

    if loaded_mask.count_ones() == 1 {
        return loaded_mask.first_set();
    }

    let modded_mask = active_modded_slots_mask(spec.kind, loaded_mask);
    match modded_mask.count_ones() {
        0 => None,
        1 => modded_mask.first_set(),
        _ => Some(pick_ditto_slot_cached(
            spec,
            loaded_mask,
            modded_mask,
            in_match,
        )),
    }
}

fn resolve_global_variant(global_id: u32) -> Option<(u8, u16)> {
    let info = global_table()?.get(global_id as usize)?;
    if info.variants.is_empty() {
        return None;
    }
    if info.variants.len() == 1 && info.variants[0].skin_mod.is_none() {
        return Some((info.variants[0].costume, info.variants[0].mod_id));
    }

    let mut active: Vec<(u8, u16)> = Vec::with_capacity(info.variants.len());
    for v in &info.variants {
        let enabled = match v.skin_mod.as_deref() {
            Some(skin) => is_skin_mod_enabled(skin),
            None => true,
        };
        if enabled && !active.contains(&(v.costume, v.mod_id)) {
            active.push((v.costume, v.mod_id));
        }
    }

    match active.len() {
        0 => None,
        1 => Some(active[0]),
        _ => {
            #[cfg(feature = "debug-log")]
            let label = info.key.as_str();
            #[cfg(not(feature = "debug-log"))]
            let label = "";
            Some(pick_global_variant_cached(
                global_id,
                &active,
                is_currently_in_match(),
                label,
            ))
        }
    }
}

fn select_variant_for_costume<'a>(
    variants: &'a [ItemVariant],
    costume: u8,
) -> Option<&'a ItemVariant> {
    let mut generic_fallback: Option<&'a ItemVariant> = None;

    for v in variants.iter().filter(|v| v.costume == costume) {
        match v.skin_mod.as_deref() {
            Some(skin) => {
                if is_skin_mod_enabled(skin) {
                    return Some(v);
                }
            }
            None => {
                if generic_fallback.is_none() {
                    generic_fallback = Some(v);
                }
            }
        }
    }

    generic_fallback
}

fn select_global_variant_for_hash<'a>(
    variants: &'a [ItemVariant],
    costume: u8,
    mod_id: u16,
) -> Option<&'a ItemVariant> {
    variants.iter().find(|v| {
        v.costume == costume
            && v.mod_id == mod_id
            && match v.skin_mod.as_deref() {
                Some(skin) => is_skin_mod_enabled(skin),
                None => true,
            }
    })
}

extern "C" fn item_file_callback(
    hash: u64,
    out_buf: *mut u8,
    len: usize,
    out_written: &mut usize,
) -> bool {
    #[cfg(feature = "debug-log")]
    let seq = CALLBACK_SEQ.fetch_add(1, Ordering::Relaxed) + 1;

    let Some(entry) = variant_table().and_then(|t| t.get(&hash)) else {
        oi_log!("CALLBACK #{}: hash {:#x} not registered", seq, hash);
        *out_written = 0;
        return false;
    };

    let chosen = match entry.owner {
        ItemOwner::Fighter(spec) => {
            let color_id = color_work_id();
            let Some(costume) = resolve_item_costume(spec, color_id) else {
                oi_log!(
                    "CALLBACK #{}: hash {:#x} [{}] unresolved owner -> vanilla",
                    seq,
                    hash,
                    spec.codename
                );
                *out_written = 0;
                return false;
            };
            match select_variant_for_costume(&entry.variants, costume) {
                Some(v) => v,
                None => {
                    oi_log!(
                        "CALLBACK #{}: hash {:#x} [{} c{:02}] no active variant -> vanilla",
                        seq,
                        hash,
                        spec.codename,
                        costume
                    );
                    *out_written = 0;
                    return false;
                }
            }
        }
        ItemOwner::Global(global_id) => {
            let Some((costume, mod_id)) = resolve_global_variant(global_id) else {
                oi_log!(
                    "CALLBACK #{}: hash {:#x} [global#{}] no active variant -> vanilla",
                    seq,
                    hash,
                    global_id
                );
                *out_written = 0;
                return false;
            };
            match select_global_variant_for_hash(&entry.variants, costume, mod_id) {
                Some(v) => v,
                None => {
                    oi_log!(
                        "CALLBACK #{}: hash {:#x} [global#{} c{:02} mod#{}] file not overridden -> vanilla",
                        seq,
                        hash,
                        global_id,
                        costume,
                        mod_id
                    );
                    *out_written = 0;
                    return false;
                }
            }
        }
    };

    let mut file = match fs::File::open(&chosen.path) {
        Ok(f) => f,
        Err(_e) => {
            oi_log!(
                "CALLBACK #{}: ERROR opening {}: {}",
                seq,
                chosen.path.display(),
                _e
            );
            *out_written = 0;
            return false;
        }
    };

    let file_len = match file.metadata() {
        Ok(m) => m.len() as usize,
        Err(_e) => {
            oi_log!(
                "CALLBACK #{}: ERROR metadata {}: {}",
                seq,
                chosen.path.display(),
                _e
            );
            *out_written = 0;
            return false;
        }
    };

    if file_len > len {
        oi_log!(
            "CALLBACK #{}: INSUFFICIENT BUFFER requested {} < file {} for {}",
            seq,
            len,
            file_len,
            chosen.path.display()
        );
        *out_written = 0;
        return false;
    }

    if file_len > 0 {
        let out_slice = unsafe { std::slice::from_raw_parts_mut(out_buf, file_len) };
        if let Err(_e) = file.read_exact(out_slice) {
            oi_log!(
                "CALLBACK #{}: ERROR reading {}: {}",
                seq,
                chosen.path.display(),
                _e
            );
            *out_written = 0;
            return false;
        }
    }

    *out_written = file_len;
    #[cfg(feature = "debug-log")]
    let owner_label = match entry.owner {
        ItemOwner::Fighter(f) => f.codename.to_string(),
        ItemOwner::Global(gid) => format!("global#{}", gid),
    };
    oi_log!(
        "CALLBACK #{}: hash {:#x} [{} c{:02} | skin={} | {}] -> {} ({} bytes)",
        seq,
        hash,
        owner_label,
        chosen.costume,
        chosen.skin_mod.as_deref().unwrap_or("*"),
        chosen.mod_name,
        chosen.path.display(),
        file_len
    );
    true
}

fn init_one_slot_items() {
    oi_log!("==================== ONE-SLOT-ITEMS START ====================");

    let mut ids = InitIds::new();
    let mut entries = load_config(&mut ids);
    discover_enabled_mods(&mut entries, &mut ids);

    if entries.is_empty() {
        oi_log!("INIT: no entries configured or auto-discovered");
    }

    for cfg in &entries {
        collect_entry(cfg);
    }

    init_probe_table();
    init_global_table(&ids);

    #[cfg(feature = "debug-log")]
    let mut registered = 0usize;

    if let Some(table) = variant_table() {
        for (_hash, entry) in table.iter() {
            if entry.max_len == 0 {
                continue;
            }
            register_callback(entry.h40.clone(), entry.max_len, item_file_callback);

            #[cfg(feature = "debug-log")]
            {
                registered += 1;
                let owner_label = match entry.owner {
                    ItemOwner::Fighter(f) => f.codename.to_string(),
                    ItemOwner::Global(gid) => {
                        let name = global_table()
                            .and_then(|g| g.get(gid as usize))
                            .map(|i| i.key.as_str())
                            .unwrap_or("?");
                        format!("global:{}", name)
                    }
                };
                let slots: Vec<String> = entry
                    .variants
                    .iter()
                    .map(|v| match (entry.owner, v.skin_mod.as_deref()) {
                        (ItemOwner::Global(_), Some(skin)) => {
                            format!("c{:02}#{}({})", v.costume, v.mod_id, skin)
                        }
                        (ItemOwner::Global(_), None) => format!("c{:02}#{}", v.costume, v.mod_id),
                        (_, Some(skin)) => format!("c{:02}({})", v.costume, skin),
                        (_, None) => format!("c{:02}", v.costume),
                    })
                    .collect();
                oi_log!(
                    "REGISTERED '{}' '{:#x}' ('{}') variants=[{}] max_len={} bytes",
                    owner_label,
                    _hash,
                    entry.c00_path,
                    slots.join(","),
                    entry.max_len
                );
            }
        }
    }

    oi_log!("SUMMARY: {} hashes registered with callbacks", registered);
    oi_log!("==================== ONE-SLOT-ITEMS READY ====================");
}

#[skyline::main(name = "one-slot-items")]
pub fn main() {
    #[cfg(feature = "debug-log")]
    reset_log();

    init_one_slot_items();

    #[cfg(feature = "fighter-diag")]
    diag::start();
}

#[cfg(feature = "fighter-diag")]
pub mod diag {
    use crate::fighters::{format_mask, SlotMask, FIGHTERS};
    use crate::{color_work_id, detect_fighter_slots};

    use smash::app::FighterManager;

    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    const POLL_MS: u64 = 1000;
    static DIAG_STARTED: AtomicBool = AtomicBool::new(false);

    pub fn start() {
        if DIAG_STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = std::thread::spawn(diag_loop);
    }

    fn diag_loop() {
        let color_id = color_work_id();
        std::thread::sleep(Duration::from_secs(5));
        oi_log!("DIAG: diagnostic thread started (1s polling)");

        let mut last_masks: Vec<SlotMask> = vec![SlotMask::EMPTY; FIGHTERS.len()];

        loop {
            std::thread::sleep(Duration::from_millis(POLL_MS));

            let Some(fm) = FighterManager::instance() else {
                last_masks.fill(SlotMask::EMPTY);
                continue;
            };
            if fm.entry_count() == 0 || !fm.is_ready_go() {
                last_masks.fill(SlotMask::EMPTY);
                continue;
            }

            for (idx, spec) in FIGHTERS.iter().enumerate() {
                let (mask, _) = detect_fighter_slots(*spec, color_id);
                if mask != last_masks[idx] {
                    last_masks[idx] = mask;
                    oi_log!(
                        "DIAG: [{}] slots={}",
                        spec.codename,
                        format_mask(mask)
                    );
                }
            }
        }
    }
}