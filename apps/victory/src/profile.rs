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
//! Then VIsta's own, over El1xr's ([`vista`]): what the survey of the other
//! emulators found El1xr leaves out or sizes for its 32-thread test PC.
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

/// VIsta's switches over El1xr's set, for a PC with `logical` processors.
/// - `VICTORY_FAULT_UNLOCKED=1`: a write fault on a block a guard walk is
///   closing opens its 4 KiB page beside the close instead of waiting for
///   the walk (VIctory-NVIDIA's, carried by Neo; El1xr has it, off). Neo:
///   the title's threads' fault time 17 to 3 ms a frame. Needs
///   `VICTORY_GUARD_4K`, which El1xr's set turns on. Not in the cache key.
/// - `VICTORY_WIDE_THREADS`: the copy loop's helper threads, half the
///   logical processors (El1xr's 16 is half of its 9950X3D's 32): 8 on a
///   5800X, where 16 for the submitting thread and 8 for the copy-back were
///   24 helpers on 16 processors beside the title's own threads. On 32 or
///   more, El1xr's value stands.
pub(crate) fn vista(logical: usize) -> Vec<(String, String)> {
    let mut out = vec![("VICTORY_FAULT_UNLOCKED".to_owned(), "1".to_owned())];
    // Textures actively downscaled for a 10 GB card (with El1xr's levels on demand):
    // no level of more than 64 tiles (4 MiB) on the card from the first frame
    // (`VICTORY_TEXTURE_SCALE=2048`, VIsta's: 64 tiles), and El1xr's shrink near the line on top
    // (`VICTORY_TEXTURE_SHRINK`, from VIctory-NVIDIA-8GB). The run of 1 December at Series X
    // with DLSS Quality still refused new textures 96 times (7,972 MB in use and 1,186 MB
    // kept for render targets against a line of 8,474), 19,547 of them waiting.
    // (2 December) Now SAGTS (`VICTORY_TEXTURE_SCALE=auto`, `crate`'s tiles::sagts): the cap starts
    // at 2048 and moves a half step a second to hold the card at 96 % with under 16 textures
    // missed a second. At a fixed 512 the Series S run of 2 December still missed 38 times.
    out.push(("VICTORY_TEXTURE_SCALE".to_owned(), "auto".to_owned()));
    out.push(("VICTORY_TEXTURE_SHRINK".to_owned(), "1".to_owned()));
    // And every large 2D texture made level by level, so those caps reach all of them: the
    // runs of 1 December had 1,626 such textures (333 MB) and 23,632 made whole (3,599 MB)
    // that were refused instead. Everything shows, smaller where the card is full.
    out.push(("VICTORY_LEVELS_ALL".to_owned(), "1".to_owned()));
    // The card copies of title memory halved for a 10 GB card: El1xr's set keeps 1,536 MB of
    // windows (draw data) and 1,536 MB of buffer copies on its 32 GB RTX 5090. The runs of
    // 1 December held 2,372 MB of them (4,739 copies) while textures were refused: 547 times
    // at Series S (7,841 MB in use, 94 % of the budget) and 452 at Series X (106 %). The
    // texture caps reach only textures with levels on demand (1,626 of them, 333 MB there);
    // the other 23,632 host textures (3,599 MB) need this room. Not to 0: El1xr's -Quality
    // mode (no windows on the card) says it costs about half the frame rate.
    out.push(("VICTORY_CARD_WINDOWS_MB".to_owned(), "768".to_owned()));
    out.push(("VICTORY_CARD_BUFFERS_MB".to_owned(), "768".to_owned()));
    // Idle textures a slot still shows let go while the card is full (the memory stack's
    // slot eviction, on El1xr's idle evict, which makes them again at their next table read):
    // the run of 1 December held ~2 GB of them "filled idle but held" while 479 texture
    // batches were refused. Five seconds unread, like El1xr's own idle time for the card.
    out.push(("VICTORY_IDLE_EVICT_S".to_owned(), "5".to_owned()));
    out.push(("VICTORY_IDLE_EVICT_CARD".to_owned(), "1".to_owned()));
    // The room kept for render targets given up once they stop growing for 20 s (El1xr has it
    // from foxhound 21b040da and trustno1 #1179, as in Gonzamen/VIctory-NVIDIA-8GB, but off):
    // every one of the 479 refusals of 1 December had 978 MB of the card kept for targets
    // that never came.
    out.push(("VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS".to_owned(), "20000".to_owned()));
    // Tables untied from their list (step 1 of reusing tables across lists and frames): a table's
    // constant buffers viewed in the host copy of the title's memory (refreshed as the title
    // writes it) rather than copied into upload memory of the list's own at each submission.
    // The run of 3 December made 441,445 such views in four minutes (~24,000 copies a frame,
    // 52 MB), and every table that held one was the list's alone. avatarmanz/VIctory-7900XTX
    // PR #363 (in El1xr, off). With El1xr's PORT_CBV_COPY_ORDER (on with it): copies into those
    // host copies run on the card in the title's order.
    out.push(("VICTORY_PORT_CBV_COPIES".to_owned(), "1".to_owned()));
    // (7 December) Binding untimed: the stack samples of binding threads (VICTORY_HITCH_STACKS_BIND)
    // found ~20% of binding's time in reading the clock (Instant::now inclusive; ~1 M reads a
    // frame), nearly all of it the table profile's per-slot parts (VICTORY_TABLE_PROF, set here
    // since 3 December) and El1xr's bind split (four laps a bind, on unless 0). Both are
    // measurements; set them in the settings file for a measuring run.
    out.push(("VICTORY_BIND_SPLIT".to_owned(), "0".to_owned()));
    // The same samples: SipHash in the maps a bind asks (`hash_one`, `sip::write`,
    // `HashMap::insert`) ~13% of binding's own time. El1xr's multiply-rotate hash for them
    // (bind_hash.rs, off in El1xr): only the hash changes, not what the maps hold.
    out.push(("VICTORY_BIND_FAST_HASH".to_owned(), "1".to_owned()));
    // VICTORY_NO_GUARDS (SandBar b64e86f2) is not set here: on this PC on 6 December it
    // left characters' skinned models as long spikes (their CPU writes went unseen) and ran
    // no faster, so it stays off; Memory > No guards still turns it on.
    if logical < 32 {
        out.push(("VICTORY_WIDE_THREADS".to_owned(), (logical / 2).clamp(2, 16).to_string()));
    }
    out
}

/// VIsta's Series S system, over El1xr's set (which is its Series X path):
/// - `VICTORY_RESOLUTION=1920x1080`: on Series S the title upscales with its
///   own FidelityFX, which takes no output past 1920x1080 (a larger one
///   crashed the title at launch: ScarlettPort #635). A resolution chosen in
///   the menu (the settings file) still wins.
/// - `VICTORY_SKIP_RT_SKIN=1`: the ray-tracing skinning passes left out (they
///   pose every animated mesh once more for structures nothing reads with
///   ray tracing off). ScarlettPort, Series S on an RTX 3060: about 60 % more
///   frames. El1xr keeps them at Series X, where leaving them out hung the
///   GPU at world entry; `VICTORY_SKIP_RT_SKIN=0` puts them back.
pub(crate) fn series_s() -> Vec<(String, String)> {
    vec![
        ("VICTORY_RESOLUTION".to_owned(), "1920x1080".to_owned()),
        ("VICTORY_SKIP_RT_SKIN".to_owned(), "1".to_owned()),
    ]
}

/// VIsta's Series X, over El1xr's set: the scene rendered smaller and
/// upscaled by NVIDIA DLSS (`VICTORY_UPSCALE=dlss`,
/// `VICTORY_UPSCALE_QUALITY=quality`: 1706x960 for a 2560x1440 output).
/// The run of 1 December on the 3080 rendered the full 2560x1440 with no
/// upscaler: the card about 68 % busy at 18 to 19 fps (84 % in 8,000-draw
/// scenes), the copy-back thread waiting 31 ms a frame for it, and the card
/// full (8,977 MB in use against a line of 8,595 MB), so textures were
/// refused. Preparing took only 18 to 24 ms. DLSS upscaling runs on any RTX
/// card (its frame generation needs an RTX 40 or 50). The menu's Upscaler
/// and Quality (the settings file) still win.
pub(crate) fn series_x() -> Vec<(String, String)> {
    vec![
        ("VICTORY_UPSCALE".to_owned(), "dlss".to_owned()),
        ("VICTORY_UPSCALE_QUALITY".to_owned(), "quality".to_owned()),
    ]
}

/// Whether this run is a Series S's: `--console series-s` (or `=series-s`),
/// or `VICTORY_CONSOLE=series-s`, which wins over the flag as the engine's
/// own choice of console does.
fn console_is_series_s(args: &[String], env: Option<&str>) -> bool {
    match env {
        Some("series-s") => true,
        Some("series-x") => false,
        _ => args.windows(2).any(|w| w[0] == "--console" && w[1] == "series-s") || args.iter().any(|a| a == "--console=series-s"),
    }
}

/// Every switch of the profile, one value each: the script's order (a
/// later one wins), then VIsta's; and the low-memory reason when that set
/// is in.
pub(crate) fn settings(low: Option<&str>, logical: usize, series_s_run: bool) -> (Vec<(String, String)>, Option<String>) {
    let mut all: Vec<(String, String)> = ALWAYS.iter().map(|&(k, v)| (k.into(), v.into())).collect();
    all.extend(table("tuned"));
    let why = low.map(str::to_owned);
    if why.is_some() {
        all.extend(table("lowMemory"));
    }
    all.extend(vista(logical));
    if series_s_run {
        all.extend(series_s());
    } else {
        all.extend(series_x());
    }
    let mut out: Vec<(String, String)> = Vec::with_capacity(all.len());
    for (k, v) in all {
        match out.iter_mut().find(|(have, _)| *have == k) {
            Some(slot) => slot.1 = v,
            None => out.push((k, v)),
        }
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
    let logical = std::thread::available_parallelism().map_or(8, |n| n.get());
    let args: Vec<String> = std::env::args().collect();
    let series_s_run = console_is_series_s(&args, std::env::var("VICTORY_CONSOLE").ok().as_deref());
    let (all, why) = settings(reason.as_deref(), logical, series_s_run);
    let mut set = 0;
    // AMD's DLLs from VIsta's folder unless the folder already named holds them: the run of
    // 2 December looked beside victory.exe and presented without frame generation.
    if let Some(dir) = fsr_dir(std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from))
        && !std::env::var_os("VICTORY_FSR_FG_DIR").is_some_and(|d| has_fsr(std::path::Path::new(&d)))
    {
        // SAFETY: forwarded from this function's contract.
        unsafe { std::env::set_var("VICTORY_FSR_FG_DIR", &dir) };
        set += 1;
    }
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

/// AMD's signed FSR 3 frame generation DLLs (never in this repository) in
/// `%LOCALAPPDATA%/VIsta/fsr`, a folder no rebuild of the runner touches:
/// that folder when the loader is there, for `VICTORY_FSR_FG_DIR` (frame
/// generation itself is turned on in the menu, `VICTORY_FRAME_GEN=fsr`).
pub(crate) fn fsr_dir(local_app_data: Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    let dir = local_app_data?.join("VIsta").join("fsr");
    has_fsr(&dir).then_some(dir)
}

/// Whether `dir` holds AMD's FidelityFX loader (or the SDK's single DLL).
pub(crate) fn has_fsr(dir: &std::path::Path) -> bool {
    ["amd_fidelityfx_loader_dx12.dll", "amd_fidelityfx_dx12.dll"]
        .iter()
        .any(|n| dir.join(n).is_file())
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
        let (all, why) = settings(None, 16, false);
        assert!(all.iter().any(|(k, v)| k == "VICTORY_OCEAN_READBACK" && v == "1"));
        assert!(why.is_none() && !all.iter().any(|(k, _)| k == "VICTORY_LIBRARY_CAP_MB"));
        let (all, why) = settings(Some("RAM"), 16, false);
        assert!(why.is_some() && all.iter().any(|(k, _)| k == "VICTORY_LIBRARY_CAP_MB"));
    }

    #[test]
    fn series_s_gets_its_own_system() {
        let value = |all: &[(String, String)], k: &str| all.iter().find(|(have, _)| have == k).map(|(_, v)| v.clone());
        let (s, _) = settings(Some("RAM"), 16, true);
        assert_eq!(value(&s, "VICTORY_RESOLUTION").as_deref(), Some("1920x1080"));
        assert_eq!(value(&s, "VICTORY_SKIP_RT_SKIN").as_deref(), Some("1"));
        let (x, _) = settings(Some("RAM"), 16, false);
        assert_eq!(value(&x, "VICTORY_RESOLUTION"), None, "Series X keeps the monitor's size");
        assert_eq!(value(&x, "VICTORY_SKIP_RT_SKIN"), None, "Series X keeps the skinning (a GPU hang without it)");
        assert_eq!(value(&x, "VICTORY_UPSCALE").as_deref(), Some("dlss"), "Series X renders smaller with DLSS");
        assert_eq!(value(&x, "VICTORY_UPSCALE_QUALITY").as_deref(), Some("quality"));
        assert_eq!(value(&s, "VICTORY_UPSCALE"), None, "Series S keeps the title's own FidelityFX");
    }

    #[test]
    fn which_console_a_run_is() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(console_is_series_s(&a(&["victory", "run", "g.exe", "--execute", "--console", "series-s"]), None));
        assert!(console_is_series_s(&a(&["victory", "run", "g.exe", "--console=series-s"]), None));
        assert!(!console_is_series_s(&a(&["victory", "run", "g.exe", "--console", "series-x"]), None));
        assert!(!console_is_series_s(&a(&["victory", "warm", "D:/game"]), None));
        assert!(console_is_series_s(&a(&["victory", "run", "g.exe", "--console", "series-x"]), Some("series-s")));
        assert!(!console_is_series_s(&a(&["victory", "run", "g.exe", "--console", "series-s"]), Some("series-x")));
    }

    #[test]
    fn the_fsr_folder_only_when_amds_loader_is_there() {
        let root = std::env::temp_dir().join(format!("vista-fsr-{}", std::process::id()));
        let dir = root.join("VIsta").join("fsr");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(fsr_dir(Some(root.clone())), None, "an empty folder");
        std::fs::write(dir.join("amd_fidelityfx_loader_dx12.dll"), b"MZ").unwrap();
        assert_eq!(fsr_dir(Some(root.clone())), Some(dir));
        assert_eq!(fsr_dir(None), None);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn vistas_switches_win_over_el1xrs_and_each_is_set_once() {
        let value = |all: &[(String, String)], k: &str| all.iter().filter(|(have, _)| have == k).map(|(_, v)| v.clone()).collect::<Vec<_>>();
        let (all, _) = settings(Some("RAM"), 16, false);
        // El1xr's set has 16; a 5800X (16 logical processors) gets 8, once.
        assert_eq!(value(&all, "VICTORY_WIDE_THREADS"), ["8"]);
        assert_eq!(value(&all, "VICTORY_FAULT_UNLOCKED"), ["1"]);
        assert_eq!(value(&all, "VICTORY_GUARD_4K"), ["1"], "fault unlocked needs the 4 KiB guards");
        assert_eq!(value(&all, "VICTORY_TEXTURE_SCALE"), ["auto"]);
        assert_eq!(value(&all, "VICTORY_TEXTURE_SHRINK"), ["1"]);
        assert_eq!(value(&all, "VICTORY_LEVELS_ALL"), ["1"], "the caps reach every large texture");
        assert_eq!(value(&all, "VICTORY_LEVELS_ON_DEMAND"), ["1"], "both texture caps need levels on demand");
        assert_eq!(value(&all, "VICTORY_CARD_WINDOWS_MB"), ["768"], "El1xr's 1536 halved, once");
        assert_eq!(value(&all, "VICTORY_CARD_BUFFERS_MB"), ["768"], "El1xr's 1536 halved, once");
        assert_eq!(value(&all, "VICTORY_IDLE_EVICT_CARD"), ["1"]);
        assert_eq!(value(&all, "VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS"), ["20000"]);
        assert_eq!(value(&all, "VICTORY_PORT_CBV_COPIES"), ["1"]);
        assert_eq!(value(&all, "VICTORY_BIND_SPLIT"), ["0"], "binding untimed");
        assert_eq!(value(&all, "VICTORY_BIND_FAST_HASH"), ["1"]);
        assert!(value(&all, "VICTORY_TABLE_PROF").is_empty(), "the table profile is a measurement");
        assert!(value(&all, "VICTORY_NO_GUARDS").is_empty(), "no guards stays off");
        // Its own test PC (32) keeps El1xr's value.
        let (all, _) = settings(None, 32, false);
        assert_eq!(value(&all, "VICTORY_WIDE_THREADS"), ["16"]);
        assert_eq!(value(&all, "VICTORY_WIDE_THREADS").len(), 1);
    }
}
