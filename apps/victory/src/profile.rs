//! VIsta's built-in profile: what El1xr's launch script sets, applied by the
//! engine itself, for front ends that start `victory.exe` with no settings of
//! their own (XSEmu's custom runner passes only its paths and
//! `run <exe> --execute --console <x>`).
//!
//! The values are read from El1xr's own script (`el1xr/lancer_victory.ps1`,
//! compiled in), so they follow it when it is updated:
//! - what it always sets: Discord off, the ocean's height maps copied back
//!   (boats sit on the sea bed without it), output at the monitor's size;
//! - its tuned set (the Neptune 2026-11-25c Series X path, with El1xr's CPU,
//!   loading and stability switches);
//! - its low-memory set, on a PC with under 48 GB of RAM or a commit limit
//!   (RAM plus page file) under 96 GB, as the script decides it
//!   (`VICTORY_LOW_MEMORY=1` forces it, `0` leaves it out).
//!
//! A switch is set only where nothing set it already: the environment (a
//! launcher, XSEmu, `--set`) and the user's settings file, which
//! `victory_core::settings::init` puts in the environment first, both win.
//! `VICTORY_BUILTIN_PROFILE=0` leaves the whole profile out.

const LANCER: &str = include_str!("../../../el1xr/lancer_victory.ps1");

/// What the script always sets, before its tuned set.
const ALWAYS: &[(&str, &str)] = &[
    ("VICTORY_DISCORD", "0"),
    ("VICTORY_OCEAN_READBACK", "1"),
    ("VICTORY_NATIVE_DEFAULT", "1"),
];

/// The `VICTORY_X = 'value'` lines of the script's `$<name> = [ordered]@{ ... }`
/// table, in order.
pub(crate) fn table(name: &str) -> Vec<(String, String)> {
    let opening = format!("${name} = [ordered]@{{");
    let mut out = Vec::new();
    let mut inside = false;
    for line in LANCER.lines() {
        let t = line.trim();
        if !inside {
            inside = t == opening;
            continue;
        }
        if t == "}" {
            break;
        }
        let Some((key, rest)) = t.split_once('=') else { continue };
        let key = key.trim();
        let rest = rest.trim();
        if !key.starts_with("VICTORY_") || !rest.starts_with('\'') {
            continue;
        }
        if let Some(end) = rest[1..].find('\'') {
            out.push((key.to_owned(), rest[1..=end].to_owned()));
        }
    }
    out
}

/// Whether the low-memory set applies, and why, as the script decides it.
fn low_memory(setting: Option<&str>, ram_mb: Option<u64>, commit_mb: Option<u64>) -> Option<String> {
    match setting {
        Some("0") => None,
        Some("1") => Some("forced on (VICTORY_LOW_MEMORY=1)".into()),
        _ => match (ram_mb, commit_mb) {
            (Some(r), c) if r < 49_152 => Some(format!("RAM {r} MB is under 48 GB (commit limit {} MB)", c.unwrap_or(0))),
            (r, Some(c)) if c < 98_304 => Some(format!("commit limit {c} MB (RAM + page file) is under 96 GB (RAM {} MB)", r.unwrap_or(0))),
            _ => None,
        },
    }
}

/// The PC's RAM and commit limit, in MB.
#[cfg(windows)]
fn memory_mb() -> (Option<u64>, Option<u64>) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: plain data the call fills in.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a sized structure.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return (None, None);
    }
    (Some(m.ullTotalPhys >> 20), Some(m.ullTotalPageFile >> 20))
}

#[cfg(not(windows))]
fn memory_mb() -> (Option<u64>, Option<u64>) {
    (None, None)
}

/// Every switch of the profile, in the order the script sets them (a later
/// one wins), and the low-memory reason when that set is in.
pub(crate) fn settings(low: Option<&str>) -> (Vec<(String, String)>, Option<String>) {
    let mut out: Vec<(String, String)> = ALWAYS.iter().map(|&(k, v)| (k.into(), v.into())).collect();
    out.extend(table("tuned"));
    let why = low.map(str::to_owned);
    if why.is_some() {
        out.extend(table("lowMemory"));
    }
    (out, why)
}

/// Applies the profile where nothing set a switch. Returns how many it set,
/// and the low-memory reason; None when it is turned off.
///
/// # Safety
/// Only while the process has one thread and nothing has read the settings.
pub(crate) unsafe fn apply() -> Option<(usize, Option<String>)> {
    if std::env::var_os("VICTORY_BUILTIN_PROFILE").is_some_and(|v| v == "0") {
        return None;
    }
    let (ram, commit) = memory_mb();
    let setting = std::env::var("VICTORY_LOW_MEMORY").ok();
    let reason = low_memory(setting.as_deref(), ram, commit);
    let (all, why) = settings(reason.as_deref());
    let mut set = 0;
    for (k, v) in all {
        if std::env::var_os(&k).is_none() {
            // SAFETY: forwarded from this function's contract.
            unsafe { std::env::set_var(&k, &v) };
            set += 1;
        }
    }
    if let Some(why) = &why
        && std::env::var_os("VICTORY_LOW_MEMORY_PROFILE").is_none()
    {
        // SAFETY: as above.
        unsafe { std::env::set_var("VICTORY_LOW_MEMORY_PROFILE", why) };
    }
    Some((set, why))
}

/// A `run` under a front end that names the data folder (XSEmu does) and
/// keeps no output: its log goes to `<data dir>/logs/run-<time>.log` too
/// (`VICTORY_LOG_FILE`), the newest five kept. Set before logging starts.
///
/// # Safety
/// Only while the process has one thread and nothing has read the settings.
pub(crate) unsafe fn log_file_for_run() {
    const KEPT: usize = 5;
    if std::env::args().nth(1).as_deref() != Some("run") || std::env::var_os("VICTORY_LOG_FILE").is_some() {
        return;
    }
    let Some(data) = std::env::var_os("VICTORY_DATA_DIR").filter(|d| !d.is_empty()) else { return };
    let dir = std::path::PathBuf::from(data).join("logs");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(entries) = std::fs::read_dir(&dir) {
        let mut logs: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("run-") && n.ends_with(".log")))
            .collect();
        logs.sort();
        while logs.len() >= KEPT {
            let _ = std::fs::remove_file(logs.remove(0));
        }
    }
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // SAFETY: forwarded from this function's contract.
    unsafe { std::env::set_var("VICTORY_LOG_FILE", dir.join(format!("run-{secs}.log"))) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scripts_tables_are_read_whole() {
        let tuned = table("tuned");
        assert!(tuned.len() > 200, "tuned set: {} switches", tuned.len());
        assert!(tuned.iter().any(|(k, v)| k == "VICTORY_RELAY" && v == "2"));
        assert!(tuned.iter().all(|(k, _)| k.starts_with("VICTORY_")));
        let low = table("lowMemory");
        assert!(low.iter().any(|(k, _)| k == "VICTORY_LIBRARY_CAP_MB"), "{low:?}");
        assert!(table("nothing-of-the-kind").is_empty());
    }

    #[test]
    fn low_memory_as_the_script_decides() {
        assert!(low_memory(None, Some(32_000), Some(57_000)).is_some(), "32 GB of RAM");
        assert!(low_memory(None, Some(65_000), Some(90_000)).is_some(), "commit under 96 GB");
        assert!(low_memory(None, Some(65_000), Some(140_000)).is_none());
        assert!(low_memory(Some("0"), Some(16_000), Some(20_000)).is_none());
        assert!(low_memory(Some("1"), Some(128_000), Some(256_000)).is_some());
    }

    #[test]
    fn the_profile_always_has_the_oceans_readback() {
        let (all, why) = settings(None);
        assert!(all.iter().any(|(k, v)| k == "VICTORY_OCEAN_READBACK" && v == "1"));
        assert!(why.is_none() && !all.iter().any(|(k, _)| k == "VICTORY_LIBRARY_CAP_MB"));
        let (all, why) = settings(Some("RAM"));
        assert!(why.is_some() && all.iter().any(|(k, _)| k == "VICTORY_LIBRARY_CAP_MB"));
    }
}
