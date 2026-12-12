//! First run installer for the AWG kernel module and tools
//! Detects distro and runs matching steps
//!
//! Debian : builds the vendored tools and DKMS module from git submodule.

use crate::awg::Awg;
use anyhow::{anyhow, bail, Context, Result};
use std::fs;
use std::process::Command;
use std::sync::mpsc::Sender;

const TOOLS_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/amneziawg-tools/src");
const MODULE_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/amneziawg-linux-kernel-module/src");
const MODULE_VER: &str = "1.0.0"; /// version of the vendored module. Version in its dkms.conf

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distro {
    Nixos,
    Arch,
    Debian,
    Fedora,
    Other,
}

/// Messages from installer thread to ui
pub enum Event {
    Line(String),
    Done(Result<(), String>),
}

pub fn detect() -> Distro {
    let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let id: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("ID=").or_else(|| l.strip_prefix("ID_LIKE=")))
        .flat_map(|v| {
            v.trim_matches('"')
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect();
    let has = |s: &str| id.iter().any(|i| i == s);
    if has("arch") {
        Distro::Arch
    } else if has("debian") || has("ubuntu") {
        Distro::Debian
    } else if has("fedora") {
        Distro::Fedora
    } else if has("nixos") {
        Distro::Nixos
    } else {
        Distro::Other
    }
}

/// One install step
pub struct Step {
    pub desc: String,
    pub root: bool,
    pub argv: Vec<String>,
}

fn step(desc: &str, root: bool, argv: &[&str]) -> Step {
    Step {
        desc: desc.to_string(),
        argv: argv.iter().map(|s| s.to_string()).collect(),
        root,
    }
}

fn kernel_release() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn deb_arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch" => "arm64",
        _ => "amd64",
    }
}

fn dpkg_installed(pkg: &str) -> bool {
    Command::new("dpkg").args(["-s", pkg]).output().map(|o| o.status.success()).unwrap_or(false)
}

/// For distro, `none` -> manually install
pub fn plan(distro: Distro) -> Option<Vec<Step>> {
    match distro {
        Distro::Debian => {
            let headers = format!("linux-headers-{}", deb_arch());
            let dkms_dir = format!("DKMSDIR=/usr/src/amneziawg-{MODULE_VER}");
            let mut deps = vec!["git", "make", "gcc", "dkms"];
            let kernel_headers = format!("linux-headers-{}", kernel_release());
            if !dpkg_installed(&kernel_headers) {
                deps.push(headers.as_str());
            }
            let mut apt_args = vec!["apt-get", "install", "-y"];
            apt_args.extend(deps);

            Some(vec![
                Step {
                    desc: "install build depends".into(),
                    argv: apt_args.iter().map(|s| s.to_string()).collect(),
                    root: true,
                },
                step("build awg tools", false, &["make", "-C", TOOLS_SRC]),
                step("install awg tools", true, &["make", "-C", TOOLS_SRC, "install"]),
                step("install module into DKMS", true, &["make", "-C", MODULE_SRC, "dkms-install", dkms_dir.as_str()]),
                step("register module with DKMS", true, &["dkms", "add", "-m", "amneziawg", "-v", MODULE_VER]),
                step("build module", true, &["dkms", "build", "-m", "amneziawg", "-v", MODULE_VER]),
                step("install module", true, &["dkms", "install", "-m", "amneziawg", "-v", MODULE_VER]),
                step("refresh index", true, &["depmod", "-a"]),
            ])
        },

        Distro::Nixos | Distro::Arch | Distro::Fedora | Distro::Other => None
    }
}

/// run steps one by one
pub fn run(awg: &Awg, steps: &[Step], tx: &Sender<Event>) -> Result<()> {
    let say = |line: String| {
        let _ = tx.send(Event::Line(line));  
    };

    let build_user = std::env::var("SUDO_USER").ok();
    for s in steps {
        say(format!("» {}", s.desc));
        let (bin, args) = s.argv.split_first().ok_or_else(|| anyhow!("empty step"))?;
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let result = if s.root {
            awg.sudo_run(bin, &args)
        } else {
            let mut cmd = match &build_user {
                Some(u) => {
                    let mut c = Command::new("sudo");
                    c.args(["-u", u.as_str(), bin.as_str()]);
                    c
                }
                None => Command::new(bin),
            };

            let out = cmd.args(&args).output().with_context(|| format!("cannot run {bin}"))?;
            if !out.status.success() {
                bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
            }
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        };

        match result {
            Ok(out) => {
                for l in out.lines() {
                    say(l.to_string());
                }
            }
            Err(e) => {
                say(format!("x {e:#}"));
                return Err(e);
            }
        }
    }
    Ok(())
}

/// shown text when automatic install is not possible.
pub fn manual_hint(distro: Distro) -> &'static str {
    match distro {
        Distro::Nixos => "NixOS: enable programs.awg-tui.kernelModule in your configuration",
        Distro::Arch => "Arch: yay -S amneziawg-dkms amneziawg-tools (AUR)",
        _ => "install amneziawg kernel module and tools manually, see the project README",
    }
}
