//! Shared steps: build vendored AmneziaWG tools and DKMS module from source
//! Sources are looked up at runtime, so a release archive works from any directory

use std::path::{Path, PathBuf};
use super::{step, Step};

const MODULE_VER: &str = "1.0.0";

/// Directory with `amneziawg-tools/` and `amneziawg-linux-kernel-module/` inside.
/// Checked in order: $AWG_TUI_SRC, `vendor/` next to the binary,
/// /usr/share/awg-tui/vendor, and the tree this binary was built from.
fn vendor_root() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("AWG_TUI_SRC") {
        candidates.push(PathBuf::from(p));
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf))
    {
        candidates.push(dir.join("vendor"));
    }
    candidates.push(PathBuf::from("/usr/share/awg-tui/vendor"));
    candidates.push(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/vendor")));
    candidates.into_iter().find(|c| c.join("amneziawg-tools/src/Makefile").is_file())
}

/// Steps for the vendored build, placed after `prereq` (distro packages).
/// Returns None when the sources cannot be found.
pub fn build_steps(prereq: Vec<Step>) -> Option<Vec<Step>> {
    let root = vendor_root()?;
    let tools = root.join("amneziawg-tools/src").to_string_lossy().into_owned();
    let module = root.join("amneziawg-linux-kernel-module/src").to_string_lossy().into_owned();
    let dkms_dir = format!("DKMSDIR=/usr/src/amneziawg-{MODULE_VER}");

    let mut steps = prereq;
    steps.extend([
        step("build awg tools", false, &["make", "-C", tools.as_str()]),
        step("install awg tools", true, &["make", "-C", tools.as_str(), "install"]),
        step("install module sources into DKMS", true, &["make", "-C", module.as_str(), "dkms-install", dkms_dir.as_str()]),
        step("register module with DKMS", true, &["dkms", "add", "-m", "amneziawg", "-v", MODULE_VER]),
        step("build module with DKMS", true, &["dkms", "build", "-m", "amneziawg", "-v", MODULE_VER]),
        step("install module with DKMS", true, &["dkms", "install", "-m", "amneziawg", "-v", MODULE_VER]),
        step("refresh module index", true, &["depmod", "-a"]),
    ]);
    Some(steps)
}
