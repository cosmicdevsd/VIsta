//! (VIsta) SAGTS, smooth active global texture scaling: `VICTORY_TEXTURE_SCALE=auto` (restart;
//! needs `VICTORY_LEVELS_ON_DEMAND=1`). The texture scale is no longer one fixed cap
//! ([`super::shrink::permanent`]) but one judged again every second from two things:
//! - how full the card is, as `crate::resource::room_percent_now` counts it (used, plus what is
//!   kept for render targets and card copies not made yet), against an aim of
//!   `VICTORY_SAGTS_TARGET` percent (live, 96);
//! - how many textures the draw passes missed in that second (held back because the card had no
//!   room: they show nothing new until it has), against `VICTORY_SAGTS_MISSES` (live, 16).
//!
//! The cap moves one step at a time through [`STEPS`]: each step halves the bytes the largest
//! level kept may have, so it falls between the menu's fixed sizes for most formats (128 tiles
//! keeps a 4096x4096 BC1 level and drops a 4096x4096 BC7 one). Over the aim, or past the misses,
//! it steps down one step; after a step it waits six seconds for the card to show it (two when
//! far over), and an over-full card whose use is already falling is left to fall. Eight points
//! under the aim with no misses for ten seconds in a row, and no step down in the last 45, it
//! steps up again; the levels the smaller cap kept out are then uploaded again (`texture_slots_waiting`). A lowered cap reaches textures
//! uploaded from then on; the ones already on the card go as idle eviction lets them go
//! (`VICTORY_IDLE_EVICT_CARD`) and come back smaller.
//!
//! The refusal line (`VICTORY_TEXTURE_ROOM_PERCENT`) is raised to one point over the aim (at most
//! 97) while SAGTS is on, so the card fills to the aim instead of refusing below it.
//! Line: `SAGTS:`.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use victory_core::settings::Live;

/// The caps, in 64 KiB tiles, from the most detail (0: none) to the least. One byte a texel:
/// 4096, ~2896, 2048, ~1448, 1024, ~724, 512, ~362, 256 a side, then the small levels alone
/// (`super::shrink::TAIL`, 128 and under).
pub(crate) const STEPS: [u32; 11] = [0, 256, 128, 64, 32, 16, 8, 4, 2, 1, super::shrink::TAIL];

/// The menu's sizes, the step each is: the limits' values.
const SIZES: [(&str, usize); 7] =
    [("full", 0), ("4096", 1), ("2048", 3), ("1024", 5), ("512", 7), ("256", 9), ("128", 10)];
/// Where it starts: 64 tiles (2048 a side), VIsta's old fixed scale.
const START: usize = 3;
/// Seconds a step waits for the card to show it before the next step down.
const HOLD: u32 = 6;
/// The same, far over the aim (or the misses far past the limit).
const FAR_HOLD: u32 = 2;
/// Seconds of calm (eight points under the aim, no misses) before a step up.
const CALM: u32 = 10;
/// Points under the aim that count as calm.
const MARGIN: u64 = 8;
/// Seconds after a step down in which it does not step up. The run of 2 December stepped up
/// at 88-92 % every 3-4 s (256 to ~2896 in 25 s); each step's levels uploaded again took the
/// card to 97 % and it fell back to 256: 143 steps in 31 minutes.
const COOL: u32 = 45;
/// Points over the aim (or times the misses) at which it waits only [`FAR_HOLD`] between steps.
const FAR: u64 = 3;

/// `VICTORY_SAGTS_BEST` / `VICTORY_SAGTS_WORST` (live): the largest and smallest size it may
/// pick, as [`SIZES`] names them; full and 128 (the small levels alone) when unset (the user,
/// 3 December: keep 128, it may be needed).
static BEST: Live = Live::new("VICTORY_SAGTS_BEST", |v| v.and_then(size_step).unwrap_or(0) as u64);
static WORST: Live = Live::new("VICTORY_SAGTS_WORST", |v| v.and_then(size_step).unwrap_or(STEPS.len() - 1) as u64);

/// The step a size of [`SIZES`] is.
fn size_step(value: &str) -> Option<usize> {
    SIZES.iter().find(|(n, _)| *n == value.trim()).map(|&(_, step)| step)
}

/// `step` within the limits `best`..=`worst` (a best past the worst gives way to it).
pub(crate) fn within(step: usize, best: usize, worst: usize) -> usize {
    let worst = worst.min(STEPS.len() - 1);
    step.clamp(best.min(worst), worst)
}

/// The limits now.
fn limits() -> (usize, usize) {
    (BEST.get() as usize, WORST.get() as usize)
}

static TARGET: Live = Live::new("VICTORY_SAGTS_TARGET", |v| {
    v.and_then(|v| v.trim().parse::<u64>().ok()).map_or(96, |p| p.clamp(50, 97))
});
static MISSES_OK: Live = Live::new("VICTORY_SAGTS_MISSES", |v| {
    v.and_then(|v| v.trim().parse::<u64>().ok()).map_or(16, |n| n.min(100_000))
});

/// The step now, an index into [`STEPS`].
static STEP: AtomicUsize = AtomicUsize::new(START);
/// Textures missed since the last judging, and in all.
static MISSES: AtomicU64 = AtomicU64::new(0);
static MISSED_ALL: AtomicU64 = AtomicU64::new(0);
/// The second last judged in (from 1), the percent then, the steps taken.
static SECOND: AtomicU64 = AtomicU64::new(0);
static PERCENT: AtomicU64 = AtomicU64::new(0);
static CHANGES: AtomicU64 = AtomicU64::new(0);
static STATE: Mutex<State> = Mutex::new(State { step: START, calm: 0, hold: 0, cool: 0, last: 0 });

/// What the judging carries from one second to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct State {
    /// An index into [`STEPS`].
    pub(crate) step: usize,
    /// Calm seconds in a row.
    pub(crate) calm: u32,
    /// Seconds left before the next step down (unless far over).
    pub(crate) hold: u32,
    /// Seconds left before a step up may come.
    pub(crate) cool: u32,
    /// The percent of the last second.
    pub(crate) last: u64,
}

/// `VICTORY_TEXTURE_SCALE=auto` with levels on demand, read once.
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let auto = std::env::var("VICTORY_TEXTURE_SCALE").is_ok_and(|v| v.trim() == "auto");
        let levels = std::env::var_os("VICTORY_LEVELS_ON_DEMAND").is_some_and(|v| v == "1");
        if auto && !levels {
            tracing::warn!("SAGTS: VICTORY_TEXTURE_SCALE=auto needs VICTORY_LEVELS_ON_DEMAND=1; textures keep full size");
        }
        auto && levels
    })
}

/// The refusal line SAGTS needs: one point over the aim, at most 97 (0 while off).
pub(crate) fn line() -> u64 {
    if on() { (TARGET.get() + 1).min(97) } else { 0 }
}

/// A texture a draw pass held back for want of room.
pub(crate) fn missed() {
    if on() {
        MISSES.fetch_add(1, Relaxed);
        MISSED_ALL.fetch_add(1, Relaxed);
    }
}

/// The next state after a second at `percent` of the card with `misses` missed textures,
/// aiming at `target` percent and at most `limit` misses.
pub(crate) fn next(s: State, percent: u64, misses: u64, target: u64, limit: u64) -> State {
    let falling = percent + 1 < s.last;
    let mut s = State { last: percent, hold: s.hold.saturating_sub(1), cool: s.cool.saturating_sub(1), ..s };
    let over = percent > target;
    let missing = misses > limit;
    let far = percent >= target + FAR || misses > limit.max(1) * FAR;
    if over || missing {
        s.calm = 0;
        // Over the aim alone and already falling: the last step is still reaching the card.
        let settling = over && !missing && falling;
        // One step at a time (the user, 2 December: slower), sooner when far over.
        let waited = if far { s.hold <= HOLD - FAR_HOLD } else { s.hold == 0 };
        if waited && (far || !settling) {
            let step = (s.step + 1).min(STEPS.len() - 1);
            if step != s.step {
                s.step = step;
                s.hold = HOLD;
            }
            s.cool = COOL;
        }
    } else if percent + MARGIN <= target && misses == 0 {
        s.calm += 1;
        if s.calm >= CALM && s.step > 0 && s.cool == 0 {
            s.step -= 1;
            s.calm = 0;
            s.hold = HOLD;
        }
    } else {
        // Near the aim, or a few misses: stay.
        s.calm = 0;
    }
    s
}

/// One byte a texel, the side of a square level of `tiles` (0: full).
fn side(tiles: u32) -> u32 {
    match tiles {
        0 => 0,
        super::shrink::TAIL => 128,
        t => (f64::from(t) * 65536.0).sqrt().round() as u32,
    }
}

/// Judges the step again once a second.
fn judge() {
    let second = crate::host::now_ms() / 1000 + 1;
    let before = SECOND.load(Relaxed);
    if before == second || SECOND.compare_exchange(before, second, Relaxed, Relaxed).is_err() {
        return;
    }
    let Some((percent, _line)) = crate::resource::room_percent_now() else {
        return;
    };
    let misses = MISSES.swap(0, Relaxed);
    let Ok(mut state) = STATE.try_lock() else {
        return;
    };
    let (target, limit) = (TARGET.get(), MISSES_OK.get());
    let was = state.step;
    *state = next(*state, percent, misses, target, limit);
    let (best, worst) = limits();
    state.step = within(state.step, best, worst);
    PERCENT.store(percent, Relaxed);
    if state.step != was {
        STEP.store(state.step, Relaxed);
        let n = CHANGES.fetch_add(1, Relaxed) + 1;
        if n <= 40 || n.is_power_of_two() {
            let tiles = STEPS[state.step];
            tracing::info!(
                most_tiles = tiles,
                side = side(tiles),
                percent,
                misses,
                target,
                limit,
                changes = n,
                "SAGTS: texture scale {} (largest level kept, one byte a texel; 0 full)",
                if state.step > was { "down" } else { "up" }
            );
        }
    }
}

/// The cap now, in tiles (0: none).
pub(crate) fn cap() -> u32 {
    judge();
    let (best, worst) = limits();
    STEPS[within(STEP.load(Relaxed), best, worst)]
}

/// For the commit line.
pub(crate) fn summary() -> Option<String> {
    on().then(|| {
        let tiles = STEPS[STEP.load(Relaxed)];
        format!(
            "SAGTS: largest level {} tiles (side {}, 0 full), {}% of the card (aim {}%), {} textures missed in all, {} steps",
            tiles,
            side(tiles),
            PERCENT.load(Relaxed),
            TARGET.get(),
            MISSED_ALL.load(Relaxed),
            CHANGES.load(Relaxed)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(step: usize) -> State {
        State { step, calm: 0, hold: 0, cool: 0, last: 90 }
    }

    #[test]
    fn over_the_aim_steps_down_and_waits() {
        let mut s = next(at(3), 97, 0, 96, 16);
        assert_eq!((s.step, s.hold), (4, HOLD));
        // Still over: waits six seconds for the step to reach the card.
        for _ in 0..HOLD - 1 {
            s = next(s, 97, 0, 96, 16);
            assert_eq!(s.step, 4);
        }
        s = next(s, 97, 0, 96, 16);
        assert_eq!(s.step, 5);
    }

    #[test]
    fn too_many_misses_steps_down_even_under_the_aim() {
        assert_eq!(next(at(3), 80, 17, 96, 16).step, 4);
        // A few misses: stays, does not grow.
        let s = next(State { calm: 2, ..at(3) }, 80, 5, 96, 16);
        assert_eq!((s.step, s.calm), (3, 0));
    }

    #[test]
    fn far_over_steps_one_at_a_time_two_seconds_apart() {
        let s = next(at(3), 99, 0, 96, 16);
        assert_eq!(s.step, 4);
        let s = next(s, 99, 0, 96, 16);
        assert_eq!(s.step, 4);
        let s = next(s, 99, 0, 96, 16);
        assert_eq!(s.step, 5);
        assert_eq!(next(at(3), 90, 49, 96, 16).step, 4);
    }

    #[test]
    fn over_but_falling_is_left_to_fall() {
        let s = State { last: 99, ..at(4) };
        assert_eq!(next(s, 97, 0, 96, 16).step, 4);
    }

    #[test]
    fn eight_calm_seconds_step_up() {
        let mut s = at(5);
        for _ in 0..CALM - 1 {
            s = next(s, 85, 0, 96, 16);
            assert_eq!(s.step, 5);
        }
        s = next(s, 85, 0, 96, 16);
        assert_eq!((s.step, s.calm), (4, 0));
        // 89 % is not calm: within eight points of the aim.
        let s = next(State { calm: CALM - 1, ..at(5) }, 89, 0, 96, 16);
        assert_eq!((s.step, s.calm), (5, 0));
    }

    #[test]
    fn no_step_up_for_thirty_seconds_after_a_step_down() {
        let mut s = next(at(3), 97, 0, 96, 16);
        assert_eq!((s.step, s.cool), (4, COOL));
        for _ in 0..COOL - 1 {
            s = next(s, 80, 0, 96, 16);
            assert_eq!(s.step, 4);
        }
        // Calm long enough, and the cool-down over: up.
        s = next(s, 80, 0, 96, 16);
        assert_eq!(s.step, 3);
    }

    #[test]
    fn it_stays_within_the_steps() {
        assert_eq!(next(at(STEPS.len() - 1), 100, 1000, 96, 16).step, STEPS.len() - 1);
        let s = next(State { calm: CALM, ..at(0) }, 50, 0, 96, 16);
        assert_eq!(s.step, 0);
        // A limit of 0 still steps down on the first miss.
        assert_eq!(next(at(3), 80, 1, 96, 0).step, 4);
    }

    #[test]
    fn sides() {
        assert_eq!(side(0), 0);
        assert_eq!(side(256), 4096);
        assert_eq!(side(128), 2896);
        assert_eq!(side(64), 2048);
        assert_eq!(side(1), 256);
        assert_eq!(side(super::super::shrink::TAIL), 128);
    }

    #[test]
    fn the_limits_hold_it() {
        assert_eq!(size_step("full"), Some(0));
        assert_eq!(size_step("1024"), Some(5));
        assert_eq!(size_step("128"), Some(STEPS.len() - 1));
        assert_eq!(size_step("bogus"), None);
        // Best 2048 (3), worst 512 (7).
        assert_eq!(within(0, 3, 7), 3);
        assert_eq!(within(5, 3, 7), 5);
        assert_eq!(within(10, 3, 7), 7);
        // A best set past the worst gives way.
        assert_eq!(within(0, 9, 5), 5);
        assert_eq!(within(10, 0, 99), 10);
    }
}
