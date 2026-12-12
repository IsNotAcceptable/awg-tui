//! Debian : build vendored tools and module from submodules

use std::fs;
use std::process::Command;
use super::{step, Step};

const TOOLS_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/amneziawg-tools/src");
const MODULE_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/amneziawg-linux-kernel-module/src");
const MODULE_VER: &str = "1.0.0";

pub fn plan() -> Vec<Step> {
    let dkms_dir = format!("DKMSDIR=/usr/src/amneziawg-{MODULE_VER}");

    // Install headers for running kernel only when they are missing
    let running_headers = format!("linux-headers-{}", kernel_release());
    let arch_headers = format!("linux-headers-{}", deb_arch());
    let mut deps = vec!["apt-get", "install", "-y", "git", "make", "gcc", "dkms"];
    if !dpkg_installed(&running_headers) {
        deps.push(arch_headers.as_str());
    }

    vec![
        step("install build depends", true, &deps),
        step("build awg tools", false, &["make", "-C", TOOLS_SRC]),
        step("install awg tools", true, &["make", "-C", TOOLS_SRC, "install"]),
        step("install module into DKMS", true, &["make", "-C", MODULE_SRC, "dkms-install", dkms_dir.as_str()]),
        step("register module with DKMS", true, &["dkms", "add", "-m", "amneziawg", "-v", MODULE_VER]),
        step("build module with DKMS", true, &["dkms", "build", "-m", "amneziawg", "-v", MODULE_VER]),
        step("install module with DKMS", true, &["dkms", "install", "-m", "amneziawg", "-v", MODULE_VER]),
        step("refresh index", true, &["depmod", "-a"]),
    ]
}

fn kernel_release() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Debian architecture name for this binary
fn deb_arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        _ => "amd64",
    }
}

/// True when dpkg already has package installed
fn dpkg_installed(pkg: &str) -> bool {
    Command::new("dpkg")
        .args(["-s", pkg])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
