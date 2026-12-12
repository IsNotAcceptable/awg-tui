//! Shared steps: build vendored AmneziaWG tools and DKMS module from submodules.

use super::{step, Step};

pub const TOOLS_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/amneziawg-tools/src");
pub const MODULE_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/amneziawg-linux-kernel-module/src");
const MODULE_VER: &str = "1.0.0";

/// distro packages come first, then tools and DKMS module.
pub fn build_steps(prereq: Vec<Step>) -> Vec<Step> {
    let dkms_dir = format!("DKMSDIR=/usr/src/amneziawg-{MODULE_VER}");
    let mut steps = prereq;
    steps.extend([
        step("build awg tools", false, &["make", "-C", TOOLS_SRC]),
        step("install awg tools", true, &["make", "-C", TOOLS_SRC, "install"]),
        step("install module sources into DKMS", true, &["make", "-C", MODULE_SRC, "dkms-install", dkms_dir.as_str()]),
        step("register module with DKMS", true, &["dkms", "add", "-m", "amneziawg", "-v", MODULE_VER]),
        step("build module with DKMS", true, &["dkms", "build", "-m", "amneziawg", "-v", MODULE_VER]),
        step("install module with DKMS", true, &["dkms", "install", "-m", "amneziawg", "-v", MODULE_VER]),
        step("refresh index", true, &["depmod", "-a"]),
    ]);
    steps
}
