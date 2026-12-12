//! First-run installer for AWG kernel module and tools.

mod debian;
mod fedora;
mod vendored;

use std::fs;
use std::process::Command;
use std::sync::mpsc::Sender;
use anyhow::{anyhow, bail, Context, Result};
use crate::awg::Awg;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distro {
    Nixos,
    Arch,
    Debian,
    Fedora,
    Other,
}

pub fn detect() -> Distro {
    let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let ids: Vec<String> = text.lines().filter_map(|l| l.strip_prefix("ID=").or_else(|| l.strip_prefix("ID_LIKE="))).flat_map(|v| {
        v.trim_matches('"').split_whitespace().map(str::to_string).collect::<Vec<_>>()
    }).collect();
    let has = |s: &str| ids.iter().any(|i| i == s);
    if has("nixos") {
        Distro::Nixos
    } else if has("arch") {
        Distro::Arch
    } else if has("debian") || has("ubuntu") {
        Distro::Debian
    } else if has("fedora") {
        Distro::Fedora
    } else {
        Distro::Other
    }
}

pub struct Step {
    pub desc: String,
    pub argv: Vec<String>,
    pub root: bool,
}

///running kernl release, e.g. 6.12...+deb12...
fn kernel_release() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease").map(|s| s.trim().to_string()).unwrap_or_default()
}

fn step(desc: &str, root: bool, argv: &[&str]) -> Step {
    Step {
        desc: desc.to_string(),
        argv: argv.iter().map(|s| s.to_string()).collect(),
        root,
    }
}

/// Messages from the installer thread to the UI
pub enum Event {
    Line(String),
    Done(Result<(), String>),
}

pub fn plan(distro: Distro) -> Option<Vec<Step>> {
    match distro {
        Distro::Debian => Some(debian::plan()),
        Distro::Fedora => Some(fedora::plan()),
        Distro::Nixos | Distro::Arch | Distro::Other => None,
    }
}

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
                say(format!("✗ {e:#}"));
                return Err(e);
            }
        }
    }
    Ok(())
}

/// Text shown when automatic install is not possible
pub fn manual_hint(distro: Distro) -> &'static str {
    match distro {
        Distro::Nixos => "NixOS: enable the module in your configuration (see README)",
        Distro::Arch => "Arch: yay -S amneziawg-dkms amneziawg-tools (AUR)",
        _ => "install amneziawg kernel module and tools manually, see the README",
    }
}
