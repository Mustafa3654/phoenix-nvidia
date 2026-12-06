//! The worst frames, for F3 and the log: the 1% and 0.1% lows over the last
//! [`KEPT`] frames, and the freezes since the world was first drawn.
//!
//! An average hides a stutter: 60 frames of 16 ms and one of 2 s still read
//! as about 30 frames a second. The lows are the frame rate of the slowest 1%
//! and 0.1% of the frames (the mean of their lengths), and a freeze is a frame
//! of [`FREEZE_MS`] or more. Fed by the frame meter (`Meter::frame` in
//! `host.rs`) with every presented frame's length, whether F3 is shown or not.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// How many of the newest frames the lows are taken from: about a minute at 15 frames a second.
const KEPT: usize = 1000;
/// A frame this long or longer is a freeze: the game stops for a moment you can see.
pub(crate) const FREEZE_MS: f32 = 250.0;

static TIMES: Mutex<VecDeque<f32>> = Mutex::new(VecDeque::new());
static FREEZES: AtomicU32 = AtomicU32::new(0);
/// The longest freeze, in milliseconds.
static LONGEST: AtomicU32 = AtomicU32::new(0);

/// What F3 shows: the lows in frames a second (none before the first frame), the
/// freezes since the world was first drawn, and the longest of them in milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Lows {
    pub(crate) one: Option<f64>,
    pub(crate) tenth: Option<f64>,
    pub(crate) freezes: u32,
    pub(crate) longest_ms: u32,
}

/// A frame of `ms` was presented. Freezes count only once the world is drawn:
/// the loading screens' long frames are not play.
pub(crate) fn frame(ms: f32) {
    if !ms.is_finite() || ms <= 0.0 {
        return;
    }
    {
        let mut times = TIMES.lock().unwrap_or_else(|e| e.into_inner());
        if times.len() == KEPT {
            times.pop_front();
        }
        times.push_back(ms);
    }
    if ms >= FREEZE_MS && crate::world_since().is_some() {
        let n = FREEZES.fetch_add(1, Relaxed) + 1;
        let longest = LONGEST.fetch_max(ms as u32, Relaxed).max(ms as u32);
        let lows = now();
        tracing::info!(
            target: "phoenix_gpu::lows",
            "freeze: a frame of {ms:.0} ms (freeze {n} since the world was drawn, the longest {longest} ms); lows over the last {} frames: 1% {:.1} fps, 0.1% {:.1} fps",
            TIMES.lock().map_or(0, |t| t.len()),
            lows.one.unwrap_or(0.0),
            lows.tenth.unwrap_or(0.0)
        );
    }
}

/// The numbers now.
pub(crate) fn now() -> Lows {
    let mut times: Vec<f32> = TIMES.lock().unwrap_or_else(|e| e.into_inner()).iter().copied().collect();
    let (one, tenth) = lows(&mut times);
    Lows { one, tenth, freezes: FREEZES.load(Relaxed), longest_ms: LONGEST.load(Relaxed) }
}

/// The 1% and 0.1% lows of `times` (frame lengths in ms, put in order here), in frames a
/// second: 1000 over the mean length of the slowest 1% and 0.1%, at least one frame each.
fn lows(times: &mut [f32]) -> (Option<f64>, Option<f64>) {
    if times.is_empty() {
        return (None, None);
    }
    times.sort_unstable_by(|a, b| b.total_cmp(a));
    let low = |share: f64| {
        let n = ((times.len() as f64 * share).ceil() as usize).clamp(1, times.len());
        let mean = times[..n].iter().map(|&t| f64::from(t)).sum::<f64>() / n as f64;
        1e3 / mean.max(0.001)
    };
    (Some(low(0.01)), Some(low(0.001)))
}

#[cfg(test)]
mod tests {
    use super::lows;

    /// Even frames give lows equal to the frame rate; one long frame in 1000 is the whole 0.1%
    /// low and a tenth of the 1% low's frames.
    #[test]
    fn the_lows_are_the_frame_rate_of_the_slowest_frames() {
        assert_eq!(lows(&mut []), (None, None));
        let mut even = vec![50.0f32; 1000];
        let (one, tenth) = lows(&mut even);
        assert!((one.unwrap() - 20.0).abs() < 1e-9 && (tenth.unwrap() - 20.0).abs() < 1e-9);
        let mut one_freeze = vec![50.0f32; 999];
        one_freeze.push(2000.0);
        let (one, tenth) = lows(&mut one_freeze);
        // 0.1% of 1000 is the 2 s frame alone: 0.5 fps. 1%: ten frames, (2000 + 9 * 50) / 10 ms.
        assert!((tenth.unwrap() - 0.5).abs() < 1e-9);
        assert!((one.unwrap() - 1e3 / 245.0).abs() < 1e-9);
        // Fewer than 100 frames: the slowest one stands for both.
        let mut few = vec![40.0f32, 80.0];
        assert_eq!(lows(&mut few), (Some(12.5), Some(12.5)));
    }
}
