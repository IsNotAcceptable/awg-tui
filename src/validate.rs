use anyhow::{bail, Result};

/// Return error if the text cannot be usable tunnel conf
pub fn check(text: &str) -> Result<()> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    if !lines.contains(&"[Interface]") {
        bail!("no [Interface] section");

    }

    if !lines.contains(&"[Peer]") {
        bail!("no [Peer] section");
    }

    let mut has_private = false;
    for line in &lines {
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "PrivateKey" => {
                if !is_key(v) {
                    bail!("PrivateKey is not a valid base64 key");
                }
                has_private = true;
            }
            "PublicKey" | "PresharedKey" => {
                if !is_key(v) {
                    bail!("{k} is not a valid base64 key");
                }
            }
            _ => {}
        }
    }
    if !has_private {
        bail!("no PrivateKey in [Interface]");
    }
    Ok(())
}

fn is_key(v: &str) -> bool {
    v.len() == 44
        && v.ends_with('=')
        && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=')
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=";

    #[test]
    fn accepts_minimal_config() {
        let t = format!("[Interface]\nPrivateKey = {KEY}\n\n[Peer]\nPublicKey = {KEY}\n");
        assert!(check(&t).is_ok());
    }

    #[test]
    fn rejects_broken_configs() {
        assert!(check("").is_err());
        assert!(check("[Interface]\nPrivateKey = {KEY}\n").is_err());
        assert!(check("[Interface]\nPrivateKey = short\n\n[Peer]\n").is_err());
        assert!(check("[Interface]\n\n[Peer]\n").is_err());
    }
}

