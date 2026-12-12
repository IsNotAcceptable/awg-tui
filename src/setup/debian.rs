//! Debian : distro packages, then the shared vendored build.

use std::process::Command;
use super::{step, vendored, Step};

pub fn plan() -> Option<Vec<Step>> {
    // Headers for the running kernel are installed only when missing.
    let running_headers = format!("linux-headers-{}", super::kernel_release());
    let arch_headers = format!("linux-headers-{}", deb_arch());
    let mut deps = vec!["apt-get", "install", "-y", "git", "make", "gcc", "dkms"];
    if !dpkg_installed(&running_headers) {
        deps.push(arch_headers.as_str());
    }

    vendored::build_steps(vec![step("install build dependencies", true, &deps)])
}

/// Debian architecture name for this binary
fn deb_arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        _ => "amd64",
    }
}

/// True when dpkg already has the package installed
fn dpkg_installed(pkg: &str) -> bool {
    Command::new("dpkg").args(["-s", pkg]).output().map(|o| o.status.success()).unwrap_or(false)
}
