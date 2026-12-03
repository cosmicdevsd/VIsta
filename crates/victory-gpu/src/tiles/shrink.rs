//! (lowmem #463) `VICTORY_TEXTURE_SHRINK=1` (restart, off by default; needs
//! `VICTORY_LEVELS_ON_DEMAND=1`): on a card near full, host copies made level by level get the
//! card's memory for their small levels only, where they got none: blurred where they were
//! black (skin, walls, tyres on a 16 GB card).
//!
//! By how much of the card's budget is in use as `resource::room` counts it (used plus what is
//! kept for card copies and first-frame targets), against the line textures are refused at
//! (`VICTORY_TEXTURE_ROOM_PERCENT`, `line`):
//! - from five points under the line, levels of more than [`HALF`] tiles (1 MiB: a 1024x1024
//!   level of one byte a texel) get none;
//! - from the line on, levels of more than [`QUARTER`] tiles (256 KiB) get none, and new
//!   textures are made anyway while the card is under [`HARD`] percent of its budget (they were
//!   refused: black until the card had room);
//! - three points lower than where it shrank, it grows back. The levels left without memory
//!   are uploaded again then (`texture_slots_waiting`), not while it is shrunk.
//!
//! Concept from WalkEmDownTony223/VIctory-NVIDIA-8GB e7871816 (GPL-3.0: shrink from five
//! points under the refusal line, quarter at it, grow back three points lower), carried here to
//! levels on demand by tiles a level rather than a side cap at creation.
//! Line: `texture shrink:`.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

/// Tiles (64 KiB) of the largest level given while half shrunk, and while quarter shrunk.
pub(crate) const HALF: u32 = 16;
pub(crate) const QUARTER: u32 = 4;
/// (VIsta) The cap under 256: no standard level gets the card's memory, only the packed small
/// levels (the tail, every level under the card's tile shape: under 256x256 at one byte a
/// texel, 128x128 at four), so the texture shows from its tail. A texture without a tail keeps
/// its smallest level ([`allowed`]).
pub(crate) const TAIL: u32 = u32::MAX;
/// Percent of the budget past which no new texture is let through.
const HARD: u64 = 96;

/// The level cap now: 0 none, else the most tiles a level given may have.
static CAP: AtomicU32 = AtomicU32::new(0);
/// The tenth of a second the cap was last judged in, and the percent then.
static JUDGED: AtomicU64 = AtomicU64::new(0);
static PERCENT: AtomicU64 = AtomicU64::new(0);

/// `VICTORY_TEXTURE_SHRINK=1` with levels on demand, read once.
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let set = |name: &str| victory_core::settings::get(name).is_some_and(|v| v.trim() == "1");
        set("VICTORY_TEXTURE_SHRINK") && set("VICTORY_LEVELS_ON_DEMAND")
    })
}

/// The cap for `percent` of the budget in use, refusals from `line`, the cap `before`.
pub(crate) fn cap_for(percent: u64, line: u64, before: u32) -> u32 {
    let under = |points: u64| line.saturating_sub(points);
    let quarter = percent >= line || (before == QUARTER && percent >= under(3));
    let half = percent >= under(5) || (before != 0 && percent >= under(8));
    if quarter {
        QUARTER
    } else if half {
        HALF
    } else {
        0
    }
}

/// Judges the cap again, at most every tenth of a second: `percent_now` gives the percent of
/// the budget in use and the refusal line.
fn judge(percent_now: impl FnOnce() -> Option<(u64, u64)>) -> u32 {
    let tenth = crate::host::now_ms() / 100 + 1;
    let before = CAP.load(Relaxed);
    if JUDGED.swap(tenth, Relaxed) == tenth {
        return before;
    }
    let Some((percent, line)) = percent_now() else {
        return before;
    };
    PERCENT.store(percent, Relaxed);
    let cap = cap_for(percent, line, before);
    if cap != before {
        CAP.store(cap, Relaxed);
        static SAID: AtomicU64 = AtomicU64::new(0);
        let n = SAID.fetch_add(1, Relaxed) + 1;
        if n <= 12 || n.is_power_of_two() {
            tracing::info!(
                most_tiles = cap,
                percent,
                line,
                changes = n,
                "texture shrink: levels larger than this get no card memory from here on (0: none shrunk)"
            );
        }
    }
    cap
}

/// (VIsta) `VICTORY_TEXTURE_MAX_TILES=<tiles>` (restart; 0 or unset: none; needs
/// `VICTORY_LEVELS_ON_DEMAND=1`): a cap held from the first frame, not only near the line.
/// Levels of more tiles (64 KiB) never get the card's memory, so the texture is shown from
/// its next smaller level: actively downscaled. 64 keeps every level up to 4 MiB (a
/// 2048x2048 level of one byte a texel, a 4096x4096 one of half a byte goes) and drops the
/// 4096x4096 tops of the title's largest textures, which a 10 GB card cannot hold at
/// Series X with the rest. The cap near the line ([`cap_for`]) still shrinks further.
pub(crate) fn permanent() -> u32 {
    // (VIsta) `VICTORY_TEXTURE_SCALE=auto`: SAGTS judges the cap every second.
    if super::sagts::on() {
        return super::sagts::cap();
    }
    fixed()
}

/// The cap held from the first frame ([`permanent`] without SAGTS).
fn fixed() -> u32 {
    static MOST: OnceLock<u32> = OnceLock::new();
    *MOST.get_or_init(|| {
        let levels_on_demand = std::env::var_os("VICTORY_LEVELS_ON_DEMAND").is_some_and(|v| v == "1");
        // (VIsta) `VICTORY_TEXTURE_SCALE` (the menu's Texture scale) wins over the raw tiles.
        let most = std::env::var("VICTORY_TEXTURE_SCALE")
            .ok()
            .and_then(|v| scale_tiles(&v))
            .or_else(|| std::env::var("VICTORY_TEXTURE_MAX_TILES").ok().and_then(|v| v.trim().parse::<u32>().ok()))
            .unwrap_or(0);
        if levels_on_demand && most != 0 {
            tracing::info!(most_tiles = most, "texture max: levels larger than this never get card memory (VICTORY_TEXTURE_MAX_TILES)");
            most
        } else {
            0
        }
    })
}

/// (VIsta) `VICTORY_TEXTURE_SCALE`: the largest level kept, as its side at one byte a pixel
/// (BC3/BC7; a BC1 texture keeps one size larger), in 64 KiB tiles: `full` none, `2048` 64,
/// `1024` 16, `512` 4, `256` 1, `128` [`TAIL`] (the small levels alone).
pub(crate) fn scale_tiles(value: &str) -> Option<u32> {
    match value.trim() {
        "128" => Some(TAIL),
        "full" => Some(0),
        "2048" => Some(64),
        "1024" => Some(16),
        "512" => Some(4),
        "256" => Some(1),
        _ => None,
    }
}

/// The smaller of two caps, 0 meaning none and [`TAIL`] the smallest.
pub(crate) fn tighter(a: u32, b: u32) -> u32 {
    match (a, b) {
        (0, x) | (x, 0) => x,
        (TAIL, _) | (_, TAIL) => TAIL,
        (a, b) => a.min(b),
    }
}

/// The cap near the line now (0: none), judged by the card's budget.
fn reactive() -> u32 {
    if !on() {
        return 0;
    }
    judge(crate::resource::room_percent_now)
}

/// The level cap now (0: none): the one near the line and the permanent one, the smaller.
pub(crate) fn cap() -> u32 {
    // (VIsta) With SAGTS only the quarter at the line stays: under it SAGTS has the say.
    let reactive = match reactive() {
        HALF if super::sagts::on() => 0,
        r => r,
    };
    tighter(reactive, permanent())
}

/// Whether a texture the full card refuses is made anyway (its levels then get memory up to
/// the cap): shrunk to a quarter and the card under [`HARD`] percent.
pub(crate) fn lets_new() -> bool {
    reactive() == QUARTER && PERCENT.load(Relaxed) < HARD && {
        LET.fetch_add(1, Relaxed);
        true
    }
}

/// Whether the card is under [`HARD`] percent of its budget (last judged).
pub(crate) fn under_hard() -> bool {
    PERCENT.load(Relaxed) < HARD
}

/// Whether the levels left waiting may be uploaded again (nothing shrunk near the line now;
/// the permanent cap keeps its levels out for good, see [`permanent`]).
pub(crate) fn grown() -> bool {
    match reactive() {
        0 => true,
        // (VIsta) With SAGTS, the levels it lets back are uploaded again under the line.
        HALF => super::sagts::on(),
        _ => false,
    }
}

/// New textures let through while the card was full; levels kept from their tiles.
static LET: AtomicU64 = AtomicU64::new(0);
static KEPT: AtomicU64 = AtomicU64::new(0);

/// Of `levels`, the ones a level of `standard[level]` tiles may be given under `cap`; the
/// packed levels (from `standard.len()` on) always. (VIsta) Where none of `levels` would be
/// left and none of them is packed, the smallest standard level named stays: a texture with no
/// tail still shows, crummy, where it showed nothing.
pub(crate) fn allowed(standard: &[u32], levels: u32, cap: u32) -> u32 {
    if cap == 0 {
        return levels;
    }
    let mut out = levels;
    for (level, &tiles) in standard.iter().enumerate().take(32) {
        if cap == TAIL || tiles > cap {
            out &= !(1 << level);
        }
    }
    if out == 0 && levels != 0 {
        // The highest bit named is the smallest level named (a packed one would have stayed);
        // kept only where it is the texture's smallest, so a texture whose small levels are
        // not named yet gets no large one past the cap.
        let smallest = 31 - levels.leading_zeros();
        if smallest as usize + 1 >= standard.len() {
            out = 1 << smallest;
        }
    }
    if out != levels {
        KEPT.fetch_add(u64::from((levels & !out).count_ones()), Relaxed);
    }
    out
}

/// For the commit line: (new textures let through, levels kept from tiles, cap, percent).
pub(crate) fn summary() -> Option<String> {
    on().then(|| {
        format!(
            "texture shrink: cap {} tiles, {}% of budget, {} new textures let through a full card, {} levels kept small",
            CAP.load(Relaxed),
            PERCENT.load(Relaxed),
            LET.load(Relaxed),
            KEPT.load(Relaxed)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_shrink_before_the_line_and_grow_back_three_points_lower() {
        assert_eq!(cap_for(50, 93, 0), 0);
        assert_eq!(cap_for(87, 93, 0), 0);
        assert_eq!(cap_for(88, 93, 0), HALF);
        assert_eq!(cap_for(92, 93, HALF), HALF);
        assert_eq!(cap_for(93, 93, HALF), QUARTER);
        assert_eq!(cap_for(91, 93, QUARTER), QUARTER);
        assert_eq!(cap_for(89, 93, QUARTER), HALF);
        assert_eq!(cap_for(86, 93, HALF), HALF);
        assert_eq!(cap_for(84, 93, HALF), 0);
        assert_eq!(cap_for(100, 93, 0), QUARTER);
    }

    #[test]
    fn the_tighter_cap_wins_and_none_is_no_cap() {
        assert_eq!(tighter(0, 0), 0);
        assert_eq!(tighter(0, 64), 64);
        assert_eq!(tighter(HALF, 0), HALF);
        assert_eq!(tighter(HALF, 64), HALF);
        assert_eq!(tighter(QUARTER, HALF), QUARTER);
        // A permanent cap of 64 tiles drops a 4096x4096 level of one byte a texel (256 tiles)
        // and keeps 2048x2048 (64) and below.
        let standard = [256, 64, 16, 4, 1];
        assert_eq!(allowed(&standard, 0xff, tighter(0, 64)), 0b1111_1110);
    }

    #[test]
    fn the_tail_cap_keeps_the_packed_levels_and_a_tailless_texture_its_smallest() {
        // 4096 .. 256 standard, then 3 packed levels: the tail alone.
        let standard = [256, 64, 16, 4, 1];
        assert_eq!(allowed(&standard, 0xff, TAIL), 0b1110_0000);
        // No tail (one 1024x1024 level): it keeps that level rather than nothing.
        assert_eq!(allowed(&[16], 0b1, TAIL), 0b1);
        assert_eq!(allowed(&[16], 0b1, 4), 0b1);
        // Two levels, no tail, cap 1: the smaller (4 tiles) stays.
        assert_eq!(allowed(&[16, 4], 0b11, 1), 0b10);
        // Only the large level named yet: nothing, not it.
        assert_eq!(allowed(&[16, 4], 0b01, 1), 0);
        assert_eq!(tighter(TAIL, 64), TAIL);
        assert_eq!(tighter(0, TAIL), TAIL);
        assert_eq!(scale_tiles("128"), Some(TAIL));
    }

    #[test]
    fn only_levels_past_the_cap_are_kept_and_packed_ones_never() {
        // 4096 (256 tiles), 2048 (64), 1024 (16), 512 (4), 256 (1), then 3 packed levels.
        let standard = [256, 64, 16, 4, 1];
        let all = 0xff;
        assert_eq!(allowed(&standard, all, 0), all);
        assert_eq!(allowed(&standard, all, HALF), 0b1111_1100);
        assert_eq!(allowed(&standard, all, QUARTER), 0b1111_1000);
        assert_eq!(allowed(&standard, 0b1000_0001, QUARTER), 0b1000_0000);
    }
}
