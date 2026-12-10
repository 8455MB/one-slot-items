//! ============================================================================
//! ONE-SLOT-ITEMS — Skyline Plugin for Super Smash Bros. Ultimate
//!
//! Config:    sd:/ultimate/one-slot-items/item_config.txt
//!            Format: item_key,item_mod_folder,slot[,fighter[,skin_mod_folder]]
//! Log:       sd:/ultimate/one-slot-items/debug.log  (prefix [OI], reset per boot)
//!
//! Copyright (c) 2026 <8455MB>. All Rights Reserved.
//! ============================================================================

#![feature(proc_macro_hygiene)]

use std::collections::{HashMap, HashSet};
use std::convert::TryFrom;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use walkdir::WalkDir;

use arcropolis_api::*;
use smash::app::fighter;
use smash::app::{
    BattleObjectModuleAccessor, FighterManager, WorkId, WorkKind, WorkType,
};

const OI_DIR: &str = "sd:/ultimate/one-slot-items";
const CONFIG_PATH: &str = "sd:/ultimate/one-slot-items/item_config.txt";
const LOG_PATH: &str = "sd:/ultimate/one-slot-items/debug.log";
const MODS_ROOT: &str = "sd:/ultimate/mods/";
const ARCROPOLIS_ROOT: &str = "sd:/ultimate/arcropolis/";

fn reset_log() {
    let _ = fs::create_dir_all(OI_DIR);
    let _ = fs::remove_file(LOG_PATH);
}

fn oi_log(msg: &str) {
    println!("[OI] {}", msg);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_PATH)
    {
        let _ = writeln!(f, "[OI] {}", msg);
    }
}

const BATTLE_OBJECT_ID_INVALID: u32 = 0x5000_0000;
const MAX_FIGHTER_KINDS: usize = 128;

#[derive(Copy, Clone, Eq, PartialEq)]
struct FighterSpec {
    codename: &'static str,
    ui_codename: Option<&'static str>,
    kind: i32,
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

static FIGHTERS: &[FighterSpec] = &[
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

fn find_fighter_by_name(name: &str) -> Option<FighterSpec> {
    let target = normalize_fighter_alias(name);
    FIGHTERS
        .iter()
        .copied()
        .find(|f| f.codename == target)
}

fn fighter_for_item_key(key: &str) -> Option<FighterSpec> {
    let k = key.trim().to_ascii_lowercase();
    let codename = match k.as_str() {
        // Pac-Man
        "pacmanapple"
        | "pacmanbell"
        | "pacmanboss"
        | "pacmancherry"
        | "pacmankey"
        | "pacmanmelon"
        | "pacmanorange"
        | "pacmanstrawberry"
        | "poweresa" => "pacman",
        // Bowser Jr.
        "mechakoopa" => "koopajr",
        // Diddy Kong
        "banana" | "diddypeanuts" => "diddy",
        // Link / Young Link / Toon Link
        "linkbomb" | "linkarrow" => "link",
        "younglinkbomb" => "younglink",
        "toonlinkbomb" => "toonlink",
        // Peach / Daisy
        "peachdaikon" | "finalpeach" => "peach",
        "daisydaikon" | "finaldaisy" => "daisy",
        // R.O.B.
        "robotgyro" => "robot",
        // Wario
        "wariobike" | "wariobikea" | "wariobikeb" | "wariobikec" | "wariobiked" | "wariobikee" => {
            "wario"
        }
        // Robin
        "book" | "thundersword" => "reflet",
        // Mega Man
        "metalblade" => "rockman",
        // Wii Fit Trainer
        "wiifitball" => "wiifit",
        // Villager
        "murabitofruit" | "log" | "wood" | "doll" => "murabito",
        // King K. Rool
        "kroolcrown" => "krool",
        // Snake
        "snakegrenade" | "snakecbox" => "snake",
        // Simon / Richter
        "simonholywater" => "simon",
        "richterholywater" => "richter",
        // Banjo & Kazooie
        "buddybomb" => "buddy",
        // Steve
        "pickelobject" | "pickelbomb" => "pickel",
        _ => return None,
    };
    find_fighter_by_name(codename)
}

#[allow(improper_ctypes)]
extern "C" {
    #[link_name = "_ZN3app16sv_battle_object15module_accessorEj"]
    fn sv_module_accessor(object_id: u32) -> *mut BattleObjectModuleAccessor;

    #[link_name = "_ZN3app7utility8get_kindEPKNS_26BattleObjectModuleAccessorE"]
    fn utility_get_kind(module_accessor: *const BattleObjectModuleAccessor) -> i32;
}

const ATOMIC_UNSET: AtomicU32 = AtomicU32::new(u32::MAX);
static LAST_PROBE_MASKS: [AtomicU32; MAX_FIGHTER_KINDS] = [ATOMIC_UNSET; MAX_FIGHTER_KINDS];

fn color_work_id() -> WorkId {
    let raw_color_id = ((WorkType::Int as u32) << 0x1C)
        | ((WorkKind::Instance as u32) << 0x18)
        | (0x42 & 0x00FF_FFFF);
    WorkId::try_from(raw_color_id).expect("Invalid COLOR WorkId")
}

fn mask_to_slots(mask: u8) -> Vec<u8> {
    (0..8u8).filter(|&c| (mask & (1 << c)) != 0).collect()
}

fn format_slot_list(slots: &[u8]) -> String {
    let names: Vec<String> = slots.iter().map(|c| format!("c{:02}", c)).collect();
    format!("[{}]", names.join(","))
}

fn format_mask(mask: u8) -> String {
    format_slot_list(&mask_to_slots(mask))
}

fn is_any_loaded(paths: &[String]) -> bool {
    paths.iter().any(|p| is_file_loaded(hash40(p)))
}

fn probe_ui_mask(prefix: &str, codename: &str, ui_alt: Option<&str>) -> u8 {
    let mut mask = 0u8;
    for c in 0..8u8 {
        let p = format!("ui/replace/chara/{}/{}_{}_{:02}.bntx", prefix, prefix, codename, c);
        let mut hit = is_file_loaded(hash40(&p));
        if !hit {
            if let Some(alt) = ui_alt {
                let p_alt = format!("ui/replace/chara/{}/{}_{}_{:02}.bntx", prefix, prefix, alt, c);
                hit = is_file_loaded(hash40(&p_alt));
            }
        }
        if hit {
            mask |= 1 << c;
        }
    }
    mask
}

fn probe_fighter_loaded_slots(spec: FighterSpec) -> (u8, u8, u8, u8) {
    let mut body_mask: u8 = 0;

    for c in 0..8u8 {
        let body_paths = [
            format!("fighter/{}/model/body/c{:02}/model.numdlb", spec.codename, c),
            format!("fighter/{}/model/body/c{:02}/model.numatb", spec.codename, c),
            format!("fighter/{}/model/body/c{:02}/model.nusktb", spec.codename, c),
        ];
        if is_any_loaded(&body_paths) {
            body_mask |= 1 << c;
        }
    }

    let chara3_mask = probe_ui_mask("chara_3", spec.codename, spec.ui_codename);
    let chara4_mask = probe_ui_mask("chara_4", spec.codename, spec.ui_codename);
    let chara1_mask = probe_ui_mask("chara_1", spec.codename, spec.ui_codename);

    let packed = (body_mask as u32)
        | ((chara3_mask as u32) << 8)
        | ((chara4_mask as u32) << 16)
        | ((chara1_mask as u32) << 24);
    let idx = spec.kind as usize;
    if idx < MAX_FIGHTER_KINDS && LAST_PROBE_MASKS[idx].swap(packed, Ordering::Relaxed) != packed {
        oi_log(&format!(
            "PROBE FILE_LOADED [{}]: chara4={} chara3={} body={} chara1={}",
            spec.codename,
            format_mask(chara4_mask),
            format_mask(chara3_mask),
            format_mask(body_mask),
            format_mask(chara1_mask),
        ));
    }

    (body_mask, chara3_mask, chara4_mask, chara1_mask)
}

fn detect_fighter_slots(spec: FighterSpec, color_id: WorkId) -> (Vec<u8>, bool, String) {
    let mut in_match = false;
    let mut live_slots: Vec<u8> = Vec::new();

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
            let kind = unsafe { utility_get_kind(acc) };
            if kind != spec.kind {
                continue;
            }
            let work = unsafe { (*acc).work() };
            if work.is_virtual() {
                continue;
            }
            let color = work.get_int(color_id);
            if (0..=255).contains(&color) {
                let c = color as u8;
                if !live_slots.contains(&c) {
                    live_slots.push(c);
                }
            }
        }
    }

    if !live_slots.is_empty() {
        live_slots.sort_unstable();
        let desc = format!(
            "[{}] FighterManager slots={}",
            spec.codename,
            format_slot_list(&live_slots)
        );
        return (live_slots, in_match, desc);
    }

    let (body_mask, chara3_mask, chara4_mask, _chara1_mask) = probe_fighter_loaded_slots(spec);
    let (chosen_mask, source) = if chara4_mask != 0 {
        (chara4_mask, "chara4")
    } else if chara3_mask != 0 {
        (chara3_mask, "chara3")
    } else {
        (body_mask, "body")
    };

    let probed_slots = mask_to_slots(chosen_mask);
    let desc = if probed_slots.is_empty() {
        format!(
            "[{}] no loaded slots (chara4={}, chara3={}, body={})",
            spec.codename,
            format_mask(chara4_mask),
            format_mask(chara3_mask),
            format_mask(body_mask),
        )
    } else {
        format!(
            "[{}] via is_file_loaded({}={})",
            spec.codename,
            source,
            format_slot_list(&probed_slots)
        )
    };

    (probed_slots, in_match, desc)
}

#[cfg(feature = "fighter-diag")]
fn resolve_fighter_costume(spec: FighterSpec, color_id: WorkId) -> (Option<u8>, String) {
    let (slots, _in_match, desc) = detect_fighter_slots(spec, color_id);
    if slots.len() == 1 {
        (Some(slots[0]), desc)
    } else {
        (None, desc)
    }
}

const DITTO_PRELOAD_CACHE_MS: u128 = 4_000;

struct DittoMatchCache {
    slots: Vec<u8>,
    chosen_costume: u8,
    rolled_at_ms: u128,
    saw_in_match: bool,
}

struct DittoState {
    rng_state: u64,
    per_fighter: HashMap<i32, DittoMatchCache>,
}

impl DittoState {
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

static DITTO_STATE: Mutex<Option<DittoState>> = Mutex::new(None);

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn active_modded_slots_for_fighter(spec: FighterSpec, candidate_slots: &[u8]) -> Vec<u8> {
    let Some(table) = variant_table() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for &slot in candidate_slots {
        let has_active_mod = table.values().any(|entry| {
            entry.fighter.kind == spec.kind
                && entry.variants.iter().any(|v| {
                    v.costume == slot
                        && match v.skin_mod.as_deref() {
                            Some(skin) => is_skin_mod_enabled(skin),
                            None => true,
                        }
                })
        });
        if has_active_mod {
            out.push(slot);
        }
    }
    out
}

fn pick_ditto_slot_cached(
    spec: FighterSpec,
    loaded_slots: &[u8],
    modded_slots: &[u8],
    in_match: bool,
) -> u8 {
    let now_ms = now_millis();
    let Ok(mut guard) = DITTO_STATE.lock() else {
        return modded_slots[0];
    };
    let state = guard.get_or_insert_with(|| DittoState {
        rng_state: 0,
        per_fighter: HashMap::new(),
    });

    if let Some(entry) = state.per_fighter.get_mut(&spec.kind) {
        let same_slots = entry.slots.as_slice() == loaded_slots;
        let still_valid = modded_slots.contains(&entry.chosen_costume);
        let within_preload = !entry.saw_in_match
            && now_ms.saturating_sub(entry.rolled_at_ms) < DITTO_PRELOAD_CACHE_MS;

        if same_slots && still_valid && (in_match || within_preload) {
            if in_match {
                entry.saw_in_match = true;
            }
            return entry.chosen_costume;
        }
    }

    let idx = (state.next_random() % modded_slots.len() as u64) as usize;
    let winner = modded_slots[idx];

    state.per_fighter.insert(
        spec.kind,
        DittoMatchCache {
            slots: loaded_slots.to_vec(),
            chosen_costume: winner,
            rolled_at_ms: now_ms,
            saw_in_match: in_match,
        },
    );

    oi_log(&format!(
        "DITTO [{}]: loaded={} modded={} -> RANDOM WINNER: c{:02}",
        spec.codename,
        format_slot_list(loaded_slots),
        format_slot_list(modded_slots),
        winner
    ));

    winner
}

fn resolve_item_costume(spec: FighterSpec, color_id: WorkId) -> (Option<u8>, String) {
    let (loaded_slots, in_match, detect_desc) = detect_fighter_slots(spec, color_id);
    if loaded_slots.is_empty() {
        return (None, detect_desc);
    }

    if loaded_slots.len() == 1 {
        return (Some(loaded_slots[0]), detect_desc);
    }

    let modded_slots = active_modded_slots_for_fighter(spec, &loaded_slots);
    match modded_slots.len() {
        0 => (
            None,
            format!(
                "{} (ditto with no active mods in {})",
                detect_desc,
                format_slot_list(&loaded_slots)
            ),
        ),
        1 => {
            let only = modded_slots[0];
            (
                Some(only),
                format!(
                    "{} -> ditto with 1 active mod (c{:02})",
                    detect_desc, only
                ),
            )
        }
        _ => {
            let winner = pick_ditto_slot_cached(spec, &loaded_slots, &modded_slots, in_match);
            (
                Some(winner),
                format!(
                    "{} -> ditto random({}) = c{:02}",
                    detect_desc,
                    format_slot_list(&modded_slots),
                    winner
                ),
            )
        }
    }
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
        let e = match entry {
            Ok(x) => x,
            Err(_) => continue,
        };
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
    let inner = content
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']');
    inner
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
    oi_log(&format!(
        "SKIN WORKSPACE: '{}' ({}) loaded with {} active hashes",
        ws_name,
        list_path.display(),
        hashes.len()
    ));
    Some(hashes)
}

fn skin_hash_candidates(skin_mod: &str) -> Vec<(String, u64)> {
    let clean = skin_mod.trim().trim_end_matches(&['/', '\\'][..]);
    let name_only = clean.strip_prefix(MODS_ROOT).unwrap_or(clean);

    let raw = vec![
        format!("sd:/ultimate/mods/{}", name_only),
        format!("ultimate/mods/{}", name_only),
        format!("mods/{}", name_only),
        name_only.to_string(),
        format!("sd:/ultimate/mods/{}/", name_only),
        format!("ultimate/mods/{}/", name_only),
        format!("mods/{}/", name_only),
    ];

    let mut out = Vec::with_capacity(raw.len() * 2);
    for s in raw {
        let lower = s.to_ascii_lowercase();
        out.push((s.clone(), hash40(&s).as_u64()));
        if lower != s {
            out.push((lower.clone(), hash40(&lower).as_u64()));
        }
    }
    out
}

fn is_skin_mod_enabled(skin_mod: &str) -> bool {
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
        for (cand, h) in &candidates {
            if is_mod_enabled(hash40(cand)) {
                oi_log(&format!(
                    "SKIN RESOLVED: '{}' -> ACTIVE via is_mod_enabled('{}') ({:#x})",
                    skin_mod, cand, h
                ));
                resolver.cache.insert(skin_mod.to_string(), true);
                return true;
            }
        }
    }

    if let Some(ref ws_hashes) = resolver.workspace_hashes {
        for (cand, h) in &candidates {
            if ws_hashes.contains(h) {
                oi_log(&format!(
                    "SKIN RESOLVED: '{}' -> ACTIVE via workspace('{}') (hash {})",
                    skin_mod, cand, h
                ));
                resolver.cache.insert(skin_mod.to_string(), true);
                return true;
            }
        }
    }

    let ws_count = resolver
        .workspace_hashes
        .as_ref()
        .map(|s| s.len())
        .unwrap_or(0);
    oi_log(&format!(
        "SKIN RESOLVED: '{}' -> INACTIVE (api={}.{}, ws_hashes={})",
        skin_mod, ver.major, ver.minor, ws_count
    ));
    resolver.cache.insert(skin_mod.to_string(), false);
    false
}

struct ItemVariant {
    costume: u8,
    mod_name: String,
    skin_mod: Option<String>,
    declared_len: usize,
    path: PathBuf,
}

struct HashEntry {
    c00_path: String,
    fighter: FighterSpec,
    variants: Vec<ItemVariant>,
}

static mut VARIANT_TABLE: Option<HashMap<u64, HashEntry>> = None;

fn variant_table_mut() -> &'static mut HashMap<u64, HashEntry> {
    unsafe {
        let table = &raw mut VARIANT_TABLE;
        if (*table).is_none() {
            *table = Some(HashMap::new());
        }
        (*table).as_mut().unwrap()
    }
}

fn variant_table() -> Option<&'static HashMap<u64, HashEntry>> {
    unsafe { (*(&raw const VARIANT_TABLE)).as_ref() }
}

struct ConfigEntry {
    key: String,
    mod_name: String,
    costume: u8,
    fighter: FighterSpec,
    skin_mod: Option<String>,
}

fn parse_slot(txt: &str) -> Option<u8> {
    let s = txt.trim();
    if s.len() == 3 && s.starts_with('c') && s[1..].chars().all(|c| c.is_ascii_digit()) {
        s[1..].parse::<u8>().ok()
    } else {
        None
    }
}

fn load_config() -> Vec<ConfigEntry> {
    let content = match fs::read_to_string(CONFIG_PATH) {
        Ok(c) => c,
        Err(e) => {
            oi_log(&format!("CONFIG: missing config ({}): plugin disabled", e));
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
            oi_log(&format!(
                "CONFIG WARN: line {} rejected (format: item_key,item_mod,slot[,fighter[,skin_mod]])",
                lineno + 1
            ));
            continue;
        }
        let (key, mod_name, slot_txt) = (parts[0], parts[1], parts[2]);
        if key.is_empty() || mod_name.is_empty() {
            oi_log(&format!(
                "CONFIG WARN: line {} rejected (empty item_key or mod folder)",
                lineno + 1
            ));
            continue;
        }

        let fighter = if parts.len() >= 4 && !parts[3].is_empty() {
            match find_fighter_by_name(parts[3]) {
                Some(f) => f,
                None => {
                    oi_log(&format!(
                        "CONFIG WARN: line {} rejected (unknown fighter '{}'; e.g., diddy, pacman, koopajr, link)",
                        lineno + 1,
                        parts[3]
                    ));
                    continue;
                }
            }
        } else {
            match fighter_for_item_key(key) {
                Some(f) => f,
                None => {
                    oi_log(&format!(
                        "CONFIG WARN: line {} rejected (item key '{}' has no auto-detected fighter; add 4th field, e.g.: {},{},{},diddy)",
                        lineno + 1,
                        key,
                        key,
                        mod_name,
                        slot_txt
                    ));
                    continue;
                }
            }
        };

        let skin_mod = parts
            .get(4)
            .map(|s| s.trim().trim_end_matches(&['/', '\\'][..]))
            .filter(|s| !s.is_empty())
            .map(|s| {
                let clean = s.strip_prefix(MODS_ROOT).unwrap_or(s);
                let skin_path = Path::new(MODS_ROOT).join(clean);
                if !skin_path.exists() {
                    oi_log(&format!(
                        "CONFIG WARN: line {} skin '{}' does not exist under {}",
                        lineno + 1,
                        clean,
                        MODS_ROOT
                    ));
                }
                clean.to_string()
            });

        match parse_slot(slot_txt) {
            Some(costume) => out.push(ConfigEntry {
                key: key.to_string(),
                mod_name: mod_name.to_string(),
                costume,
                fighter,
                skin_mod,
            }),
            None => oi_log(&format!(
                "CONFIG WARN: line {} rejected (invalid slot '{}', expected cNN)",
                lineno + 1,
                slot_txt
            )),
        }
    }

    oi_log(&format!(
        "CONFIG: {} valid entries loaded from {}",
        out.len(),
        CONFIG_PATH
    ));
    out
}

fn slot_of_rel(rel: &str) -> Option<String> {
    rel.split('/')
        .find(|seg| seg.len() == 3 && seg.starts_with('c') && seg[1..].chars().all(|c| c.is_ascii_digit()))
        .map(|s| s.to_string())
}

fn c00_equivalent(rel: &str, src_slot: &str) -> String {
    let pat = format!("/{}/", src_slot);
    if rel.contains(&pat) {
        rel.replacen(&pat, "/c00/", 1)
    } else {
        rel.replacen(src_slot, "c00", 1)
    }
}

fn collect_entry(cfg: &ConfigEntry) {
    let mod_root = Path::new(MODS_ROOT).join(&cfg.mod_name);
    if !mod_root.exists() {
        oi_log(&format!(
            "ENTRY WARN: mod '{}' does not exist under {}, entry ignored",
            cfg.mod_name, MODS_ROOT
        ));
        return;
    }

    let src_slot = format!("c{:02}", cfg.costume);
    let logical_prefix = format!("item/{}/", cfg.key);
    let mut found = 0usize;

    for entry in WalkDir::new(&mod_root) {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        if !entry.path().is_file() {
            continue;
        }

        let rel_raw = match entry.path().strip_prefix(&mod_root) {
            Ok(r) => r.to_string_lossy().replace('\\', "/"),
            Err(_) => continue,
        };

        if !rel_raw.starts_with(&logical_prefix) {
            continue;
        }
        if slot_of_rel(&rel_raw).as_deref() != Some(src_slot.as_str()) {
            continue;
        }

        let c00_path = c00_equivalent(&rel_raw, &src_slot);
        let hash = hash40(&c00_path).as_u64();

        let declared_len = match fs::metadata(entry.path()) {
            Ok(m) => m.len() as usize,
            Err(e) => {
                oi_log(&format!(
                    "ENTRY WARN: failed to read metadata for {}: {}",
                    entry.path().display(),
                    e
                ));
                continue;
            }
        };

        let table = variant_table_mut();
        let hash_entry = table.entry(hash).or_insert_with(|| HashEntry {
            c00_path: c00_path.clone(),
            fighter: cfg.fighter,
            variants: Vec::new(),
        });

        if hash_entry
            .variants
            .iter()
            .any(|v| v.costume == cfg.costume && v.skin_mod == cfg.skin_mod)
        {
            oi_log(&format!(
                "ENTRY WARN: duplicate variant for '{}' (slot c{:02}, skin='{}') (keeping first)",
                c00_path,
                cfg.costume,
                cfg.skin_mod.as_deref().unwrap_or("<none>")
            ));
            continue;
        }

        hash_entry.variants.push(ItemVariant {
            costume: cfg.costume,
            mod_name: cfg.mod_name.clone(),
            skin_mod: cfg.skin_mod.clone(),
            declared_len,
            path: entry.path().to_path_buf(),
        });
        found += 1;

        oi_log(&format!(
            "VARIANT '{}' '{:#x}' ('{}') c{:02} skin='{}' -> {} ({} bytes)",
            cfg.fighter.codename,
            hash,
            c00_path,
            cfg.costume,
            cfg.skin_mod.as_deref().unwrap_or("*"),
            entry.path().display(),
            declared_len
        ));
    }

    if found == 0 {
        oi_log(&format!(
            "ENTRY WARN: entry '{}' produced no files (mod '{}' with slot '{}'?)",
            cfg.key, cfg.mod_name, src_slot
        ));
    }
}

fn select_variant_for_costume<'a>(
    variants: &'a [ItemVariant],
    costume: u8,
) -> (Option<&'a ItemVariant>, Vec<&'a str>) {
    let mut checked_skins = Vec::new();
    let mut generic_fallback: Option<&'a ItemVariant> = None;

    for v in variants.iter().filter(|v| v.costume == costume) {
        match v.skin_mod.as_deref() {
            Some(skin) => {
                checked_skins.push(skin);
                if is_skin_mod_enabled(skin) {
                    return (Some(v), checked_skins);
                }
            }
            None => {
                if generic_fallback.is_none() {
                    generic_fallback = Some(v);
                }
            }
        }
    }

    (generic_fallback, checked_skins)
}

static CALLBACK_SEQ: AtomicU64 = AtomicU64::new(0);

extern "C" fn item_file_callback(
    hash: u64,
    out_buf: *mut u8,
    len: usize,
    out_written: &mut usize,
) -> bool {
    let seq = CALLBACK_SEQ.fetch_add(1, Ordering::Relaxed) + 1;

    let Some(entry) = variant_table().and_then(|t| t.get(&hash)) else {
        oi_log(&format!("CALLBACK #{}: hash {:#x} not registered", seq, hash));
        *out_written = 0;
        return false;
    };

    let color_id = color_work_id();
    let (costume_opt, diag_info) = resolve_item_costume(entry.fighter, color_id);

    let Some(costume) = costume_opt else {
        oi_log(&format!(
            "CALLBACK #{}: hash {:#x} -> unresolved owner ({}), falling back to vanilla",
            seq, hash, diag_info
        ));
        *out_written = 0;
        return false;
    };

    let (chosen_opt, checked_skins) = select_variant_for_costume(&entry.variants, costume);
    let Some(chosen) = chosen_opt else {
        if checked_skins.is_empty() {
            oi_log(&format!(
                "CALLBACK #{}: hash {:#x} -> {} no mod for c{:02}, falling back to vanilla",
                seq, hash, diag_info, costume
            ));
        } else {
            oi_log(&format!(
                "CALLBACK #{}: hash {:#x} -> {} c{:02} no active skin among [{}], falling back to vanilla",
                seq,
                hash,
                diag_info,
                costume,
                checked_skins.join(", ")
            ));
        }
        *out_written = 0;
        return false;
    };

    match fs::read(&chosen.path) {
        Ok(data) => {
            if data.len() > len {
                oi_log(&format!(
                    "CALLBACK #{}: INSUFFICIENT BUFFER requested {} < file {} for {}",
                    seq,
                    len,
                    data.len(),
                    chosen.path.display()
                ));
                *out_written = 0;
                return false;
            }
            unsafe {
                std::ptr::copy_nonoverlapping(data.as_ptr(), out_buf, data.len());
            }
            *out_written = data.len();

            oi_log(&format!(
                "CALLBACK #{}: hash {:#x} [{} c{:02} | skin={} | {}] -> {} (buf: {} / decl: {} / served: {} bytes)",
                seq,
                hash,
                entry.fighter.codename,
                costume,
                chosen.skin_mod.as_deref().unwrap_or("*"),
                chosen.mod_name,
                chosen.path.display(),
                len,
                chosen.declared_len,
                data.len()
            ));
            true
        }
        Err(e) => {
            oi_log(&format!(
                "CALLBACK #{}: ERROR reading {}: {}",
                seq,
                chosen.path.display(),
                e
            ));
            *out_written = 0;
            false
        }
    }
}

fn init_one_slot_items() {
    oi_log("==================== ONE-SLOT-ITEMS START ====================");

    let entries = load_config();
    if entries.is_empty() {
        oi_log("ITEM INIT: no valid entries found, no callbacks registered");
    }

    for cfg in &entries {
        collect_entry(cfg);
    }

    let mut registered = 0usize;
    if let Some(table) = variant_table() {
        for (hash, entry) in table.iter() {
            let max_len = entry
                .variants
                .iter()
                .map(|v| v.declared_len)
                .max()
                .unwrap_or(0);
            if max_len == 0 {
                continue;
            }
            let h40 = hash40(&entry.c00_path);
            register_callback(h40, max_len, item_file_callback);
            registered += 1;

            let slots: Vec<String> = entry
                .variants
                .iter()
                .map(|v| match v.skin_mod.as_deref() {
                    Some(skin) => format!("c{:02}({})", v.costume, skin),
                    None => format!("c{:02}", v.costume),
                })
                .collect();
            oi_log(&format!(
                "REGISTERED '{}' '{:#x}' ('{}') variants=[{}] max_len={} bytes",
                entry.fighter.codename,
                hash,
                entry.c00_path,
                slots.join(","),
                max_len
            ));
        }
    }

    oi_log(&format!(
        "SUMMARY: {} hashes registered with callbacks. Source ITEM mods must remain DISABLED in your mod manager.",
        registered
    ));

    oi_log("==================== ONE-SLOT-ITEMS READY ====================");
}

#[skyline::main(name = "one-slot-items")]
pub fn main() {
    reset_log();
    init_one_slot_items();

    #[cfg(feature = "fighter-diag")]
    diag::start();
}

// OPTIONAL DIAGNOSTICS

#[cfg(feature = "fighter-diag")]
pub mod diag {
    use crate::{color_work_id, oi_log, resolve_fighter_costume, FIGHTERS};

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
        oi_log("DIAG: diagnostic thread started (1s polling)");

        let mut last_states: Vec<Option<u8>> = vec![None; FIGHTERS.len()];

        loop {
            std::thread::sleep(Duration::from_millis(POLL_MS));

            let Some(fm) = FighterManager::instance() else {
                last_states.fill(None);
                continue;
            };
            if fm.entry_count() == 0 || !fm.is_ready_go() {
                last_states.fill(None);
                continue;
            }

            for (idx, spec) in FIGHTERS.iter().enumerate() {
                let (costume_opt, info) = resolve_fighter_costume(*spec, color_id);
                if costume_opt != last_states[idx] {
                    last_states[idx] = costume_opt;
                    oi_log(&format!("DIAG: state changed -> {}", info));
                }
            }
        }
    }
}