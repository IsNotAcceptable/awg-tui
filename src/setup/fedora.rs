//! Fedora / RHEL: distro packages, then the shared vendored build (no COPR).

use std::fs;
use super::{step, vendored, Step};

pub fn plan() -> Option<Vec<Step>> {
    let mut prereq = Vec::new();
    if is_rhel() {
        // DKMS is not in base RHEL repositories
        // it comes from EPEL.
        prereq.push(step("enable EPEL (provides DKMS on RHEL)", true, &["dnf", "-y", "install", "epel-release"]));
    }
    let kernel_devel = format!("kernel-devel-{}", super::kernel_release());
    prereq.push(step("install build dependencies", true, &["dnf", "-y", "install", "git", "make", "gcc", "dkms", kernel_devel.as_str()]));
    vendored::build_steps(prereq)
}

/// True when /etc/os-release names RHEL
fn is_rhel() -> bool {
    let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
    text.lines().any(|l| {
        (l.starts_with("ID=") || l.starts_with("ID_LIKE="))
            && l.split_once('=').is_some_and(|(_, v)| {
                v.trim_matches('"').split_whitespace().any(|w| w == "rhel")
            })
    })
}
