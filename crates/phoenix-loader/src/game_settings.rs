//! The title's own graphics settings, chosen in F1 (DETAIL page, `PHOENIX_GAME_*`): shadows,
//! light, distances, textures and water, each at its own level.
//!
//! The title keeps its settings in one block (`BLOCK_SIZE` bytes) and makes a block current in
//! one function of its settings manager, the apply. In place of its entry, our values go into
//! the block the title is about to make current, so every reader sees them, the start's first
//! apply among them. A row that applies at once is handed over the way the title's own menu
//! changes a setting: at the entry of the condition of the manager's update, which the title
//! asks every frame, a copy of the current block with the new values goes to the manager's set
//! (its vtable slot); the update then commits it through the apply. Rows the title only takes
//! with a frame reset are written at the start and held for the run, as F1 says.
//!
//! The places (offsets of the block's fields, the two functions, the manager's fields and the
//! set's slot) are larp's (github.com/gamingwithhomie/larp, GPL-3.0), for
//! game_scarlett_master.exe 1.0.2.1; each function's first bytes are compared before anything
//! is changed, and nothing is changed for another build.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

/// The size of a settings block.
const BLOCK_SIZE: usize = 0x6F8;

/// How a field is stored.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Bool,
    I32,
    F32,
}

/// A row of the DETAIL page: its variable, its field in the block, the least and most value
/// F1 offers (a number set by hand is held between them), and whether it applies at once.
struct Opt {
    var: &'static str,
    at: usize,
    kind: Kind,
    least: f64,
    most: f64,
    live: bool,
}

/// Written by `gen_detail.py` from larp's table, by topic.
#[rustfmt::skip]
const OPTS: &[Opt] = &[
    // <options>
    Opt { var: "PHOENIX_GAME_DIRECTIONAL_SHADOW_QUALITY", at: 0x4a0, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_LOCAL_SHADOW_QUALITY", at: 0x4b8, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_SHADOW_SOFT_SHADOWS", at: 0x5ac, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_DIRECTIONAL_SCREEN_SPACE_SHADOW_QUALITY", at: 0x50c, kind: Kind::F32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_SHADOW_GRASS_SHADOWS", at: 0x5a4, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_SHADOW_LONG_SHADOWS", at: 0x5a8, kind: Kind::Bool, least: 0.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_SHADOW_PARTICLE_SHADOWS", at: 0x5a9, kind: Kind::Bool, least: 0.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_SHADOW_ALPHA_SHADOW_QUALITY", at: 0x59c, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_SHADOW_ALPHA_TINTED_SHADOWS", at: 0x5a0, kind: Kind::Bool, least: 0.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_WORLD_HEIGHT_SHADOW_QUALITY", at: 0x614, kind: Kind::F32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_LIGHTING_QUALITY", at: 0x4b4, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_GLOBAL_ILLUMINATION_QUALITY", at: 0x4a8, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_REFLECTION_QUALITY", at: 0x4c4, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_MIRROR_QUALITY", at: 0x4bc, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_SSRO_SAMPLE_COUNT", at: 0x5b8, kind: Kind::I32, least: 1.0, most: 8.0, live: true },
    Opt { var: "PHOENIX_GAME_VOLUMETRICS_QUALITY", at: 0x4d8, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_VOLUMETRICS_LIGHTING_QUALITY", at: 0x5e0, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_VOLUMETRICS_RAYMARCH_RESOLUTION_UNCLAMPED", at: 0x5e8, kind: Kind::Bool, least: 0.0, most: 1.0, live: false },
    Opt { var: "PHOENIX_GAME_TIMECYCLE_QUALITY", at: 0x61c, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_SUBSURFACE_SCATTER_QUALITY", at: 0x4c8, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_ALPHA_TRANSMISSION", at: 0x4f4, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_LENS_FLARES_SCREEN_RES_DIV_EXPONENT", at: 0x568, kind: Kind::I32, least: 0.0, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_LOD_SCALE", at: 0x524, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_SMALL_CULL_THRESHOLD", at: 0x55c, kind: Kind::F32, least: 0.0, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_GRASS_LOD", at: 0x518, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_VEHICLE_LOD_BIAS", at: 0x5d4, kind: Kind::F32, least: -1.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_VEHICLE_HD_COUNT", at: 0x5dc, kind: Kind::I32, least: 0.0, most: 8.0, live: true },
    Opt { var: "PHOENIX_GAME_IMPOSTER_QUALITY", at: 0x5d0, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_TREE_QUALITY", at: 0x5c8, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_TREE_TESSELLATION_ENABLED", at: 0x5cc, kind: Kind::Bool, least: 0.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_TESSELLATION", at: 0x4d0, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_POM_QUALITY", at: 0x584, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_DEEPSURFACE_QUALITY", at: 0x508, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_DECAL_QUALITY", at: 0x500, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_PARTICLE_QUALITY", at: 0x4c0, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_FUR_DISPLAY_QUALITY", at: 0x514, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_HAIR_SIMULATION_QUALITY", at: 0x520, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_HAIR_GPU_MEMORY_BUDGET", at: 0x51c, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_VRS_ENABLED", at: 0x619, kind: Kind::Bool, least: 0.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_MANUAL_MIP_BIAS", at: 0x620, kind: Kind::F32, least: -2.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_TEXTURE_STREAMING_QUALITY", at: 0x564, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_MAX_TEX_UPGRADES_PER_FRAME", at: 0x560, kind: Kind::I32, least: 1.0, most: 40.0, live: true },
    Opt { var: "PHOENIX_GAME_DECORATION_RESOLUTION_SHIFT", at: 0x504, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_PED_MAX_TEXTURE_QUALITY", at: 0x57c, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_PED_PROP_MAX_TEXTURE_QUALITY", at: 0x580, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_VEHICLE_MAX_TEXTURE_QUALITY", at: 0x5d8, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_WEAPON_MAX_TEXTURE_QUALITY", at: 0x610, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_GLOBAL", at: 0x528, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_BUILDINGS", at: 0x538, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_OBJECTS", at: 0x53c, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_HD", at: 0x540, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_ORPHAN_HD", at: 0x544, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_LOD", at: 0x548, kind: Kind::F32, least: 0.5, most: 8.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_MAT_HIGH", at: 0x52c, kind: Kind::F32, least: 0.0625, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_MAT_MED", at: 0x530, kind: Kind::F32, least: 0.125, most: 2.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_MAT_LOW", at: 0x534, kind: Kind::F32, least: 0.25, most: 4.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_SLOD1", at: 0x54c, kind: Kind::F32, least: 1.0, most: 16.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_SLOD2", at: 0x550, kind: Kind::F32, least: 2.0, most: 32.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_SLOD3", at: 0x554, kind: Kind::F32, least: 4.0, most: 64.0, live: true },
    Opt { var: "PHOENIX_GAME_TEX_LOD_SCALE_SLOD4", at: 0x558, kind: Kind::F32, least: 8.0, most: 128.0, live: true },
    Opt { var: "PHOENIX_GAME_WATER_QUALITY", at: 0x4dc, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_WATER_LIGHTING_QUALITY", at: 0x5ec, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_WATER_REFLECTION_RES_X", at: 0x5f0, kind: Kind::I32, least: 256.0, most: 2048.0, live: true },
    Opt { var: "PHOENIX_GAME_WATER_REFLECTION_RES_Y", at: 0x5f4, kind: Kind::I32, least: 128.0, most: 1024.0, live: true },
    Opt { var: "PHOENIX_GAME_WATER_REFLECTION_SSR", at: 0x5f8, kind: Kind::Bool, least: 0.0, most: 1.0, live: true },
    Opt { var: "PHOENIX_GAME_WATER_SIMULATION_QUALITY", at: 0x604, kind: Kind::I32, least: 0.0, most: 3.0, live: false },
    Opt { var: "PHOENIX_GAME_WATER_SURFACE_WAVE_SIM_QUALITY", at: 0x608, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    Opt { var: "PHOENIX_GAME_WATER_TESSELLATION_QUALITY", at: 0x60c, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
    // </options>
];

/// The apply and the update's condition: offset in the image and first bytes.
const APPLY: (usize, &[u8]) = (0x1D7_0C40, &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53]);
const NEEDS_UPDATE: (usize, &[u8]) = (0x4F_6C90, &[0x8B, 0x91, 0x40, 0x08, 0x00, 0x00, 0xB0, 0x01]);
/// In the manager: its current block, its pending and restart-pending flags; and the set's
/// slot in its vtable.
const CURRENT_AT: usize = 0x848;
const PENDING_FLAG_AT: usize = 0x2488;
const RESTART_FLAG_AT: usize = 0x248B;
const SET_SLOT: usize = 0x40;

static APPLY_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static ASK_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
/// `phoenix_core::GAME_SETTINGS_CHANGED` as last handed over.
static SEEN: AtomicU32 = AtomicU32::new(0);

struct State {
    /// The title's own value of each row, read at its first apply.
    title: Vec<Option<f64>>,
    /// What this run writes for each row: the start's value for a row that waits for the next
    /// start, the last one handed over for one that applies at once.
    running: Vec<Option<f64>>,
    applied: bool,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The value asked for a row now: its variable, held between its least and most.
fn asked(o: &Opt) -> Option<f64> {
    let v: f64 = std::env::var(o.var).ok()?.trim().parse().ok()?;
    v.is_finite().then(|| v.clamp(o.least, o.most))
}

/// Whether any row is asked for: without one, the hooks go in only to take F1's changes.
fn any_asked() -> bool {
    OPTS.iter().any(|o| asked(o).is_some())
}

/// Reads a field of a settings block.
///
/// # Safety
/// `block` is a settings block of [`BLOCK_SIZE`] bytes.
unsafe fn read(block: *const u8, o: &Opt) -> f64 {
    // SAFETY: inside the block (the table's offsets are below its size).
    unsafe {
        let p = block.add(o.at);
        match o.kind {
            Kind::Bool => f64::from(p.read()),
            Kind::I32 => f64::from(p.cast::<i32>().read_unaligned()),
            Kind::F32 => f64::from(p.cast::<f32>().read_unaligned()),
        }
    }
}

/// Writes a field of a settings block.
///
/// # Safety
/// As [`read`], and the block writable.
unsafe fn write(block: *mut u8, o: &Opt, v: f64) {
    // SAFETY: as in `read`.
    unsafe {
        let p = block.add(o.at);
        match o.kind {
            Kind::Bool => p.write(u8::from(v != 0.0)),
            Kind::I32 => p.cast::<i32>().write_unaligned(v.round() as i32),
            Kind::F32 => p.cast::<f32>().write_unaligned(v as f32),
        }
    }
}

/// A number for the log.
fn number(v: f64) -> String {
    let t = format!("{v:.3}");
    t.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// In place of the apply `(manager, block, flag)`: our values into `block`, then the apply.
extern "system" fn applied(manager: usize, block: usize, flag: u32) -> u64 {
    // SAFETY: the title's block, about to be read whole on this thread.
    unsafe { applying(block as *mut u8) };
    // SAFETY: the function as it was, with its own arguments.
    let original: extern "system" fn(usize, usize, u32) -> u64 = unsafe { std::mem::transmute(APPLY_ORIGINAL.load(Ordering::Acquire)) };
    original(manager, block, flag)
}

/// In place of the update's condition `(manager)`: a change of F1's first, then the condition.
extern "system" fn asking_hook(manager: usize) -> u64 {
    // SAFETY: the title's settings manager, at the entry of its update's condition.
    unsafe { asking(manager) };
    // SAFETY: the function as it was, with its argument.
    let original: extern "system" fn(usize) -> u64 = unsafe { std::mem::transmute(ASK_ORIGINAL.load(Ordering::Acquire)) };
    original(manager)
}

/// # Safety
/// `block` is the title's settings block, writable, read by no other thread meanwhile.
unsafe fn applying(block: *mut u8) {
    let mut guard = state();
    let s = guard.get_or_insert_with(|| State {
        title: vec![None; OPTS.len()],
        running: OPTS.iter().map(asked).collect(),
        applied: false,
    });
    let first = !s.applied;
    s.applied = true;
    let mut ours = Vec::new();
    for (i, o) in OPTS.iter().enumerate() {
        // SAFETY: the caller's block.
        let was = unsafe { read(block, o) };
        match s.running[i] {
            None => s.title[i] = Some(was),
            Some(v) => {
                if first {
                    s.title[i] = Some(was);
                    ours.push(format!("{} {} (the game's {})", short(o.var), number(v), number(was)));
                }
                // SAFETY: as above.
                unsafe { write(block, o, v) };
            }
        }
    }
    if first {
        println!(
            "game detail  the game's first settings apply: {}",
            if ours.is_empty() { "nothing of F1's DETAIL page asked".to_owned() } else { ours.join(", ") }
        );
    }
}

/// A row's name for the log.
fn short(var: &str) -> String {
    var.trim_start_matches("PHOENIX_GAME_").to_ascii_lowercase()
}

/// # Safety
/// `manager` is the title's settings manager, at the entry of its update's condition.
unsafe fn asking(manager: usize) {
    let now = phoenix_core::GAME_SETTINGS_CHANGED.load(Ordering::Acquire);
    if now == SEEN.load(Ordering::Relaxed) {
        return;
    }
    // SAFETY: the manager's flag bytes (the table's offsets).
    let busy = unsafe { ((manager + PENDING_FLAG_AT) as *const u8).read() != 0 || ((manager + RESTART_FLAG_AT) as *const u8).read() != 0 };
    if busy {
        return; // a change of the title's own waits: ours at a later frame
    }
    SEEN.store(now, Ordering::Relaxed);
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    let mut copy = vec![0u128; BLOCK_SIZE.div_ceil(16)];
    let block = copy.as_mut_ptr().cast::<u8>();
    // SAFETY: the manager's current block, BLOCK_SIZE bytes, written only on this thread.
    unsafe { std::ptr::copy_nonoverlapping((manager + CURRENT_AT) as *const u8, block, BLOCK_SIZE) };
    let mut given = Vec::new();
    for (i, o) in OPTS.iter().enumerate().filter(|(_, o)| o.live) {
        let want = asked(o);
        if want == s.running[i] {
            continue;
        }
        s.running[i] = want;
        if let Some(v) = want.or(s.title[i]) {
            // SAFETY: our copy.
            unsafe { write(block, o, v) };
            given.push(format!("{}={}", short(o.var), number(v)));
        }
    }
    drop(guard);
    if given.is_empty() {
        return;
    }
    // SAFETY: the manager's vtable and its set's slot (the table); the set copies the block into
    // its pending block and keeps no pointer to ours.
    let changed = unsafe {
        let vtable = *(manager as *const usize);
        let set: extern "system" fn(usize, usize) -> u8 = std::mem::transmute(*((vtable + SET_SLOT) as *const usize));
        set(manager, block as usize)
    };
    tracing::info!(target: "phoenix_loader::game_settings", "game detail: given to the game at once: {}{}", given.join(", "), if changed & 1 != 0 { "" } else { "; it took no change" });
    drop(copy);
}

/// Hooks the apply and the update's condition in the image at `base` (`size` bytes), if both
/// are the code the table names. Without a row asked for, the hooks still go in, so F1 can
/// change the rows that apply at once.
///
/// # Safety
/// The image is mapped at `base` and none of its code runs yet.
pub unsafe fn install(base: usize, size: usize) {
    if std::env::var("PHOENIX_GAME_DETAIL_HOOK").as_deref() == Ok("0") {
        println!("game detail  off (PHOENIX_GAME_DETAIL_HOOK=0)");
        return;
    }
    for (rva, bytes) in [APPLY, NEEDS_UPDATE] {
        if rva + bytes.len() > size {
            println!("game detail  not this build: F1's DETAIL page does nothing");
            return;
        }
    }
    // SAFETY: the image is mapped and nothing runs yet (the caller); the bytes are compared.
    let apply = unsafe { crate::detour::detour(base + APPLY.0, APPLY.1, &[], applied as *const () as usize, &APPLY_ORIGINAL) };
    if let Err(e) = apply {
        println!("game detail  the settings apply is not the code expected ({e}): F1's DETAIL page does nothing");
        return;
    }
    // SAFETY: as above.
    let live = unsafe { crate::detour::detour(base + NEEDS_UPDATE.0, NEEDS_UPDATE.1, &[], asking_hook as *const () as usize, &ASK_ORIGINAL) };
    match live {
        Ok(()) => println!("game detail  hooked: {} rows, {} of them at once{}", OPTS.len(), OPTS.iter().filter(|o| o.live).count(), if any_asked() { "" } else { "; none asked yet" }),
        Err(e) => println!("game detail  hooked at the start only ({e}): changes wait for the next start"),
    }
    SEEN.store(phoenix_core::GAME_SETTINGS_CHANGED.load(Ordering::Acquire), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row lies inside the block, the rows' fields do not overlap, and their variables
    /// are F1's.
    #[test]
    fn the_rows_lie_in_the_block_apart() {
        assert!(OPTS.len() > 40);
        let mut spans: Vec<(usize, usize)> = OPTS.iter().map(|o| (o.at, o.at + if o.kind == Kind::Bool { 1 } else { 4 })).collect();
        spans.sort_unstable();
        assert!(spans.last().unwrap().1 <= BLOCK_SIZE);
        assert!(spans.windows(2).all(|w| w[0].1 <= w[1].0), "fields overlap");
        for o in OPTS {
            assert!(o.var.starts_with("PHOENIX_GAME_") && o.least <= o.most, "{}", o.var);
        }
    }

    /// A value set by hand is held between the least and the most F1 offers.
    #[test]
    fn a_value_is_held_in_its_range() {
        let o = Opt { var: "PHOENIX_GAME_TEST_RANGE", at: 0, kind: Kind::I32, least: 0.0, most: 3.0, live: true };
        // SAFETY: a variable only this test uses.
        unsafe { std::env::set_var(o.var, "7") };
        assert_eq!(asked(&o), Some(3.0));
        unsafe { std::env::set_var(o.var, " 1 ") };
        assert_eq!(asked(&o), Some(1.0));
        unsafe { std::env::set_var(o.var, "x") };
        assert_eq!(asked(&o), None);
        unsafe { std::env::remove_var(o.var) };
        assert_eq!(asked(&o), None);
    }

    /// A field is written and read back as its kind stores it.
    #[test]
    fn fields_are_written_as_their_kind() {
        let mut block = vec![0u8; BLOCK_SIZE];
        let rows = [
            Opt { var: "A", at: 0x10, kind: Kind::I32, least: 0.0, most: 3.0, live: true },
            Opt { var: "B", at: 0x20, kind: Kind::F32, least: 0.0, most: 2.0, live: true },
            Opt { var: "C", at: 0x30, kind: Kind::Bool, least: 0.0, most: 1.0, live: true },
        ];
        for (o, v) in rows.iter().zip([2.0, 0.35, 1.0]) {
            // SAFETY: our own block.
            unsafe { write(block.as_mut_ptr(), o, v) };
            assert!((unsafe { read(block.as_ptr(), o) } - v).abs() < 1e-6);
        }
    }
}
