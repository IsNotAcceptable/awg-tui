//! Fedora : module and tools from the AmneziaWG COPR repository.

//! SOON...

use super::{step, Step};

pub fn plan() -> Vec<Step> {
    vec![
        step("enable AmneziaWG COPR", true, &["dnf", "copr", "enable", "-y", "amneziavpn/amneziawg"]),
        step("install module and tools", true, &["dnf", "install", "-y", "amneziawg-dkms", "amneziawg-tools"]),
        step("refresh module index", true, &["depmod", "-a"]),
    ]
}
