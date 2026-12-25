//! MFG Unlocker (`mods\MFGUnlocker.dll`, the user's own copy; none in the
//! repository), loaded into this process when NVIDIA's frame generation is on
//! (`VICTORY_FRAME_GEN=dlss`; `VICTORY_MFG_UNLOCKER=0` leaves it out). It hooks
//! Streamline as that loads, and lets DLSS-G run on RTX 20 and 30 cards and
//! generate more than one frame on an RTX 40: `dlssg.rs` then reads the higher
//! limit from Streamline as it would a newer card's.
//!
//! After SandBar-developer/VIctory-SandBar's `load_mods` (GPL-3.0-or-later):
//! loaded before our device is made and before Streamline.

use std::path::{Path, PathBuf};

const DLL: &str = "MFGUnlocker.dll";

/// The unlocker for an executable in `exe_dir`: in a `mods` folder beside it,
/// or beside its folder (XSEmu's runner, whose `bin` a rebuild empties).
fn find(exe_dir: &Path) -> Option<PathBuf> {
    [Some(exe_dir), exe_dir.parent()]
        .into_iter()
        .flatten()
        .map(|d| d.join("mods").join(DLL))
        .find(|p| p.is_file())
}

/// Whether this run takes it: `VICTORY_FRAME_GEN` and `VICTORY_MFG_UNLOCKER`.
fn wanted(frame_gen: Option<&str>, unlocker: Option<&str>) -> bool {
    frame_gen.and_then(crate::framegen::Kind::parse) == Some(crate::framegen::Kind::Dlss)
        && unlocker.is_none_or(|v| v.trim() != "0")
}

/// Loads it for the life of the process where this run takes it and it is
/// there. Called before a device is made; a DLL that does not load costs nothing
/// but the unlock.
pub fn load_unlocker() {
    let var = |n: &str| std::env::var(n).ok();
    if !wanted(var("VICTORY_FRAME_GEN").as_deref(), var("VICTORY_MFG_UNLOCKER").as_deref()) {
        return;
    }
    let exe = std::env::current_exe().ok();
    let Some(path) = exe.as_deref().and_then(Path::parent).and_then(find) else {
        tracing::info!("frame generation: no mods\\{DLL} beside VIsta; DLSS-G as the card has it");
        return;
    };
    load(&path);
}

pub(crate) fn load(path: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: a NUL-terminated path; the module stays loaded for the life of the process.
    let (module, code) = unsafe {
        let module = LoadLibraryW(wide.as_ptr());
        (module, if module.is_null() { GetLastError() } else { 0 })
    };
    if module.is_null() {
        tracing::warn!(dll = %path.display(), code, "frame generation: MFG Unlocker did not load");
    } else {
        tracing::info!(dll = %path.display(), "frame generation: MFG Unlocker loaded");
    }
    !module.is_null()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_taken_only_with_nvidias_frame_generation() {
        assert!(wanted(Some("dlss"), None) && wanted(Some("DLSS"), Some("1")));
        assert!(!wanted(Some("dlss"), Some("0")));
        assert!(!wanted(Some("fsr"), None) && !wanted(Some("off"), Some("1")) && !wanted(None, None));
    }

    #[test]
    fn it_is_found_beside_the_executable_or_its_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        assert_eq!(find(&bin), None);
        for dir in [tmp.path(), &bin] {
            std::fs::create_dir_all(dir.join("mods")).unwrap();
            std::fs::write(dir.join("mods").join(DLL), b"").unwrap();
            assert_eq!(find(&bin), Some(dir.join("mods").join(DLL)));
        }
    }
}
