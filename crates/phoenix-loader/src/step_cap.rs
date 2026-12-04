//! The title's longest simulation step (`PHOENIX_STEP_CAP_MS`, off without
//! it). The simulation's step (game_scarlett_master.exe 1.0.2.1, +0x2226040,
//! see [`crate::frame_rate`]) is the real time since the last frame, at most
//! 1/15 s: below 15 rendered frames a second each frame moves game time
//! only 66.7 ms, so at 10 the game runs at two thirds of real speed (slow
//! motion). The cap is a constant of the read-only data (+0x6159ec0, 1/15,
//! read by other code too). One load at +0x2226045 fetches it, and it is
//! compared with the real time before and after the scale.
//!
//! Here that one load is pointed at another constant of the read-only data
//! that holds the cap asked for (one of 0.1, 0.125, 0.2 or 0.25 s, the
//! nearest found); the constant itself and its other readers stay as they
//! are. A longer step lets physics move further in one go, which the title
//! was not made for: a car through a thin wall at worst. The instruction's
//! bytes and the old constant are checked before anything is written.

/// Where the load is, its length, and where it reads.
pub const LOAD_AT: usize = 0x222_6045;
const LOAD_LEN: usize = 8;
const LOAD_OPCODE: [u8; 4] = [0xc5, 0xfa, 0x10, 0x1d];
const OLD_CAP_AT: usize = 0x615_9ec0;
/// 1/15 as the title stores it.
const OLD_CAP_BITS: u32 = 0x3d88_8889;
/// The read-only data of the build (`.rdata`).
const RDATA: (usize, usize) = (0x5f4_1000, 0x8a_0c0c);
/// Caps a constant may be found for, in seconds.
const CAPS: [f32; 4] = [0.1, 0.125, 0.2, 0.25];

/// The cap asked for in seconds (`PHOENIX_STEP_CAP_MS`, 67 to 250), the
/// nearest of [`CAPS`]. `None` if unset or outside that range (said why).
pub fn asked() -> Option<f32> {
    let spec = std::env::var("PHOENIX_STEP_CAP_MS").ok()?;
    let cap = parse(&spec);
    if cap.is_none() {
        eprintln!("Phoenix: PHOENIX_STEP_CAP_MS={spec}: expected milliseconds from 67 to 250");
    }
    cap
}

/// `125` -> 0.125; the nearest of [`CAPS`].
pub fn parse(spec: &str) -> Option<f32> {
    let ms = spec.trim().parse::<f32>().ok().filter(|ms| (67.0..=250.0).contains(ms))?;
    CAPS.iter().copied().min_by(|a, b| (a * 1000.0 - ms).abs().total_cmp(&(b * 1000.0 - ms).abs()))
}

/// The rel32 of a rip-relative load at `at` (`len` bytes) of `target`.
pub fn rel32(at: usize, len: usize, target: usize) -> Option<i32> {
    i32::try_from(target as i64 - (at + len) as i64).ok()
}

/// Where in `image` (mapped, `size` bytes) the read-only data holds `cap`
/// as an aligned float, or `None`.
fn find_constant(image: &[u8], cap: f32) -> Option<usize> {
    let bits = cap.to_bits().to_le_bytes();
    let (from, len) = RDATA;
    let data = image.get(from..from.checked_add(len)?)?;
    data.chunks_exact(4).position(|word| word == bits).map(|i| from + i * 4)
}

/// Points the title's load of its step cap at a constant holding `cap`.
/// Returns the cap set, or why not.
///
/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its
/// code yet.
#[cfg(windows)]
pub unsafe fn apply(base: usize, size: usize, cap: f32) -> Result<f32, &'static str> {
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    if LOAD_AT + LOAD_LEN > size || RDATA.0 + RDATA.1 > size {
        return Err("outside the image");
    }
    // SAFETY: the mapped image, `size` bytes (the caller's).
    let image = unsafe { std::slice::from_raw_parts(base as *const u8, size) };
    let load = &image[LOAD_AT..LOAD_AT + LOAD_LEN];
    let old = rel32(LOAD_AT, LOAD_LEN, OLD_CAP_AT).ok_or("no rel32")?;
    if load[..4] != LOAD_OPCODE || load[4..] != old.to_le_bytes() {
        return Err("the title's bytes there are not the ones expected (another build?)");
    }
    if image[OLD_CAP_AT..OLD_CAP_AT + 4] != OLD_CAP_BITS.to_le_bytes() {
        return Err("the title's step cap is not 1/15 s (another build?)");
    }
    let target = find_constant(image, cap).ok_or("no constant of that value in the read-only data")?;
    let new = rel32(LOAD_AT, LOAD_LEN, target).ok_or("no rel32")?.to_le_bytes();
    let at = base + LOAD_AT + 4;
    let mut protection = 0;
    // SAFETY: the load's four offset bytes, made writable for this and put
    // back; nothing runs them yet.
    unsafe {
        if VirtualProtect(at as *const _, 4, PAGE_EXECUTE_READWRITE, &mut protection) == 0 {
            return Err("Windows would not make it writable");
        }
        std::ptr::copy_nonoverlapping(new.as_ptr(), at as *mut u8, 4);
        VirtualProtect(at as *const _, 4, protection, &mut protection);
        FlushInstructionCache(GetCurrentProcess(), at as *const _, 4);
    }
    tracing::info!(cap_ms = cap * 1000.0, "the simulation's longest step patched (PHOENIX_STEP_CAP_MS)");
    Ok(cap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cap_asked_is_the_nearest_known() {
        assert_eq!(parse("125"), Some(0.125));
        assert_eq!(parse("100"), Some(0.1));
        assert_eq!(parse("67"), Some(0.1));
        assert_eq!(parse("180"), Some(0.2));
        assert_eq!(parse("250"), Some(0.25));
        assert_eq!(parse("300"), None);
        assert_eq!(parse("x"), None);
    }

    #[test]
    fn the_load_reads_the_old_cap() {
        // The bytes the title has at +0x2226045 (dumpbin: vmovss xmm3, [+0x6159ec0]).
        assert_eq!(rel32(LOAD_AT, LOAD_LEN, OLD_CAP_AT), Some(0x3f3_3e73));
        // (8 bytes: the next instruction is at +0x222604d.)
        assert_eq!(f32::from_bits(OLD_CAP_BITS), 1.0 / 15.0);
    }

    #[test]
    fn a_constant_is_found_in_the_read_only_data_only() {
        let mut image = vec![0u8; RDATA.0 + RDATA.1 + 16];
        image[RDATA.0 - 4..RDATA.0].copy_from_slice(&0.125f32.to_bits().to_le_bytes());
        assert_eq!(find_constant(&image, 0.125), None);
        image[RDATA.0 + 40..RDATA.0 + 44].copy_from_slice(&0.125f32.to_bits().to_le_bytes());
        assert_eq!(find_constant(&image, 0.125), Some(RDATA.0 + 40));
    }
}
