# awg-tui

Terminal UI for [AmneziaWG](https://github.com/amnezia-vpn/amneziawg-linux-kernel-module)
running as a **kernel module**. It talks to the module through `awg` / `awg-quick`.

## Usage 
### Keys

| Key | Action |
|---|---|
| `↑↓` / `j k` | select tunnel |
| `Enter` / `Space` | bring tunnel up / down (others are stopped unless `--multi`) |
| `s` | scan WARP endpoints on the running tunnel (`Enter` applies + saves, `x` stops) |
| `t` | exit check via Cloudflare trace (IP, country, `warp=on`) |
| `e` | edit config in `$EDITOR` (`sudoedit` when not root) |
| `i` / `d` | import a `.conf` / delete the selected one |
| `Tab` | Status → Config (keys masked) → Kernel log |
| `m` | `modprobe amneziawg` |
| `q` / `Esc` | quit |
| `b` | roll back the selected config to its `.conf.bak` (restarts the tunnel if up) |
| `g` | kill switch: drop all traffic except the selected tunnel and its endpoint (toggle, need nftables) |

Run it as `sudo awg-tui`, or as a user with passwordless `sudo -n` for the tools.

### Command-line options

- `-m`, `--multi`: do not bring other tunnels down when starting one
- `-a`, `--auto-rescan`: rescan endpoints automatically when a handshake goes stale

## Release archive
The release archive already contains `vendor/`. Keep it next to the binary: the installer builds AmneziaWG from it. 

## Installation
Clone repository with its submodules. They contain the AmneziaWG tools and kernel module sources:
```bash
git clone --recurse-submodules https://github.com/IsNotAcceptable/awg-tui.git
cd awg-tui
```

Then build as a normal user:
```bash
cargo build --release
```

Run with root:
```bash
sudo ./target/release/awg-tui
```

### Auto-installation
On first start, awg-tui checks for kernel module. If its missing, program asks whether to install it. On confirmation it:

- installs build dependencies with the system package manager;
- builds and installs the AmneziaWG tools (`awg`, `awg-quick`) from the `vendor/amneziawg-tools` submodule;
- installs the kernel module sources from `vendor/amneziawg-linux-kernel-module` into DKMS and builds the module for the running kernel;
- refreshes the module index and loads the module.

The output of each step appears in the Log tab while it runs.

Automatic installation is supported on:

| Distribution | Status |
|---|---|
| Debian | Tested on Debian 13 |
| Fedora | Tested on Fedora 45 |
| Arch  | Manual only: `yay -S amneziawg-dkms amneziawg-tools` (AUR) |
| NixOS | Manual only: enable the module in your configuration |
| Other | Manual only |

### Manual installation 
If automatic installation is not supported on your system, or you prefer to do it yourself:

1. Helper programs (awg-tui calls them through `PATH`):

   - `modprobe` - loading the kernel module
   - `nft` - kill switch
   - `curl` - public IP check
   - `ping` - latency
   - `journalctl` - kernel log

2. AmneziaWG tools (`awg`, `awg-quick`):

   ```bash
   cd vendor/amneziawg-tools/src
   make
   sudo make install
   ```

3. Kernel module. The module must match the running kernel. Install kernel headers, then build it with DKMS:

   ```bash
   cd vendor/amneziawg-linux-kernel-module/src
   sudo make dkms-install DKMSDIR=/usr/src/amneziawg-1.0.0
   sudo dkms add -m amneziawg -v 1.0.0
   sudo dkms build -m amneziawg -v 1.0.0
   sudo dkms install -m amneziawg -v 1.0.0
   sudo depmod -a
   ```

   Verify:

   ```bash
   modinfo amneziawg | grep version
   sudo modprobe amneziawg && lsmod | grep amnezia
   ```

   If `dkms add` reports that the module already exists, skip that step.

### NixOS

With Flakes:
```nix
inputs.awg-tui.url = "github:isnotacceptable/awg-tui";

outputs = { nixpkgs, awg-tui, ... }: {
  nixosConfigurations.myhost = nixpkgs.lib.nixosSystem {
    modules = [
      awg-tui.nixosModules.default
      { programs.awg-tui.enable = true; }
    ];
  };
};

```

Options: `programs.awg-tui.{enable,package,toolsPackage,configDir,kernelModule.enable,kernelModule.package}`

Try without flakes installing: `sudo nix run github:isnotacceptable/awg-tui`

### Notes

- **Secure Boot.** The DKMS module must be signed with a key the system trusts, or `modprobe` refuses to load it.
- **DNS.** If your tunnel config has a `DNS` line, `awg-quick` runs `resolvconf` to apply it. Without `resolvconf` (or `openresolv`), `awg-quick up` rolls the interface back. Either install one, or remove the `DNS` line from the config.
- **Editor.** `e` uses `$EDITOR`. Under `sudo`, the variable is often lost; use `sudo -E` or pass the editor explicitly, for example `sudo EDITOR="$(which nvim)" ./target/release/awg-tui`.

## Third-party components and license

This project is licensed under GPL-3.0-only (see [LICENSE](LICENSE)).

`vendor/` contains unmodified upstream sources, included as git submodules:

- [amneziawg-tools](https://github.com/amnezia-vpn/amneziawg-tools): userspace tools;
- [amneziawg-linux-kernel-module](https://github.com/amnezia-vpn/amneziawg-linux-kernel-module): kernel module, licensed under GPL-2.0 (see its `COPYING`).

The submodules are separate programs, not linked into awg-tui. Each keeps its own license.

