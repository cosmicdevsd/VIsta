//! (7 December) `VICTORY_AB_LIVE=<NAME>[,<NAME>..]` (diag, off unless set): live settings
//! switched on and off while the title runs, in phases of `VICTORY_AB_SECONDS` (15 by default),
//! from `VICTORY_AB_WAIT` seconds after the first present (150 by default: past the loading).
//!
//! Runs on this PC measured one switch per run, and the scene moved between runs (the car parked
//! elsewhere, another 2,000 draws a frame), more than the switch did. Here both states are
//! measured in the same run at the same place, phase after phase. Each phase's settings are set
//! as the settings menu sets them (`victory_core::settings::set`, so only live ones take); at its
//! end one line: `ab: phase <n> <NAME>=<0|1>..: <frames> frames in <s> s (<fps> fps,
//! <ms> ms/frame); so far on <fps> fps over <n> phases, off <fps> fps over <n>`. The first
//! second of a phase is left out (the switch reaches every thread within a frame or two).

use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The settings named, read once (none: off).
fn names() -> &'static [String] {
    static NAMES: OnceLock<Vec<String>> = OnceLock::new();
    NAMES.get_or_init(|| parse_names(std::env::var("VICTORY_AB_LIVE").ok().as_deref()))
}

fn parse_names(value: Option<&str>) -> Vec<String> {
    value
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .collect()
}

fn seconds(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

/// At each present: starts the switching thread once, if settings are named.
#[inline]
pub(crate) fn tick() {
    static STARTED: OnceLock<()> = OnceLock::new();
    if names().is_empty() || STARTED.get().is_some() {
        return;
    }
    STARTED.get_or_init(|| {
        let _ = std::thread::Builder::new().name("victory-ab".into()).spawn(run);
    });
}

/// Frames per second over each state's phases.
#[derive(Default)]
struct Totals {
    frames: [u64; 2],
    secs: [f64; 2],
    phases: [u32; 2],
}

impl Totals {
    fn add(&mut self, on: bool, frames: u64, secs: f64) {
        let i = usize::from(on);
        self.frames[i] += frames;
        self.secs[i] += secs;
        self.phases[i] += 1;
    }

    fn fps(&self, on: bool) -> f64 {
        let i = usize::from(on);
        if self.secs[i] > 0.0 { self.frames[i] as f64 / self.secs[i] } else { 0.0 }
    }
}

fn line(phase: u32, names: &[String], on: bool, frames: u64, secs: f64, t: &Totals) -> String {
    let state: Vec<String> = names.iter().map(|n| format!("{n}={}", u8::from(on))).collect();
    let fps = if secs > 0.0 { frames as f64 / secs } else { 0.0 };
    let ms = if frames > 0 { secs * 1e3 / frames as f64 } else { 0.0 };
    format!(
        "ab: phase {phase} {}: {frames} frames in {secs:.1} s ({fps:.1} fps, {ms:.1} ms/frame); \
         so far on {:.1} fps over {} phases, off {:.1} fps over {}",
        state.join(" "),
        t.fps(true),
        t.phases[1],
        t.fps(false),
        t.phases[0]
    )
}

fn set_all(names: &[String], on: bool) {
    for name in names {
        if let Err(e) = victory_core::settings::set(name, if on { "1" } else { "0" }) {
            tracing::warn!("ab: {name} not switched: {e:?}");
        }
    }
}

fn run() {
    let names = names();
    let phase_s = seconds("VICTORY_AB_SECONDS", 15).max(3);
    std::thread::sleep(Duration::from_secs(seconds("VICTORY_AB_WAIT", 150)));
    tracing::info!("ab: switching {} every {phase_s} s, off first", names.join(","));
    let mut totals = Totals::default();
    let mut on = false;
    for phase in 1u32.. {
        set_all(names, on);
        std::thread::sleep(Duration::from_secs(1));
        let (began, first) = (Instant::now(), crate::queue::presented());
        std::thread::sleep(Duration::from_secs(phase_s - 1));
        let (secs, frames) = (began.elapsed().as_secs_f64(), crate::queue::presented() - first);
        totals.add(on, frames, secs);
        tracing::info!("{}", line(phase, names, on, frames, secs, &totals));
        on = !on;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_split_and_trimmed() {
        assert_eq!(parse_names(Some(" A, B ,,C")), ["A", "B", "C"]);
        assert!(parse_names(None).is_empty());
        assert!(parse_names(Some("")).is_empty());
    }

    #[test]
    fn a_phase_line_says_both_states() {
        let mut t = Totals::default();
        t.add(false, 100, 10.0);
        t.add(true, 120, 10.0);
        let names = ["VICTORY_X".to_owned()];
        assert_eq!(
            line(2, &names, true, 120, 10.0, &t),
            "ab: phase 2 VICTORY_X=1: 120 frames in 10.0 s (12.0 fps, 83.3 ms/frame); \
             so far on 12.0 fps over 1 phases, off 10.0 fps over 1"
        );
    }
}
