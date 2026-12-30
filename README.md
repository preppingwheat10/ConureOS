# ConureOS v0.1.5 "Plume" (`conure-forge`)

ConureOS v0.1.5 **"Plume"** is an ultra-lightweight, daily-driver `x86_64` Arch-based Linux distribution engineered for **< 1 GB idle RAM**, an immutable/atomic live & Btrfs root core (`ConureRoot`) paired with persistent internal storage (`ConureNest/`), **Secure Boot (`talonlock`)** for Windows 11 dual-boot, a zero-RAM-after-exit first-boot wizard (`roost-wizard`), non-blocking security hardening with the `unleash` override CLI, reproducible GitHub Actions ISO builds, and clean hardware abstraction seams (`conure-hal`) for **`aarch64` v0.2 "Talon"**.

- **ISO Output:** `./out/ConureOS-0.1-Plume-x86_64.iso` (+ `.sha256`)
- **Recommended Medium:** `FlightDrive` (USB 3.2+ flash drive or internal SSD; no 4.3 GB DVD-R ceiling while keeping base SquashFS lean)
- **Persistent Workspace:** `ConureNest/` bind-mounted at `/mnt/nest` (runtime state JSON: `/run/conure-nest.json`)
- **Root Partition Label:** `ConureRoot`

---

## Namespace Map

| Layer | Components |
| --- | --- |
| **Repo & Artifact** | `conure-forge/`, `ConureOS-0.1-Plume-x86_64.iso`, `FlightDrive`, `ConureRoot`, `ConureNest/` |
| **Rust Userland (`rust-userland/`)** | `conure-hal` (shared `x86_64`/`aarch64` trait crate), `nestkeeper`, `plumage`, `molt`, `wingspan`, `roost`, `chirp` |
| **Canopy Scripts & Units** | `conure-nest.service`, `perch-sync`, `conure-sense`, `hatch`, `cage`, `beak-sync` |
| **Security & Maintenance Pack** | `perchguard` (`nftables`), `eggshell` (LUKS2 `argon2id`), `ringband` (UUID trust pinning), `featherback` v2 (atomic Btrfs snapshots & rollback), `talonlock` (Secure Boot via `sbctl`), `beakcheck` (weekly staged-only `fwupd` LVFS check), `wingman` (`udev` hotplug quirk watcher), `unleash` (warning-gated override CLI) |
| **First-Boot & CI** | `roost-wizard` (zero-RAM-after-exit setup in `foot`), `.github/workflows/build-iso.yml`, `docs/BENCHMARKS.md` |

---

## Boot Modes (Kernel Cmdline Flags)

All bootloaders (`efiboot`/systemd-boot, GRUB, and Syslinux) expose the same three modes:

1. **Live Cartridge (default):** `archisobasedir=arch copytoram`
2. **Hatch — Partition / Co-Install:** `archisobasedir=arch copytoram os_install=partition`
3. **Hatch — Wipe Entire Disk:** `archisobasedir=arch copytoram os_install=wipe`

---

## Persistent Workspace (`ConureNest/`)

```text
ConureNest/
├── apps/
│   ├── flatpak/          # FLATPAK_USER_DIR (runs directly off disk)
│   ├── payloads/         # Local .AppImage & portable binaries
│   ├── state.json        # Written by `plumage`
│   └── flatpak.list
├── canopy/
│   ├── bottles/          # Wine/Bottles prefixes & .tar.zst archives
│   ├── waydroid/         # Android container data (ext4 / installed)
│   └── darling/          # On-demand macOS layer
├── config/               # User configs, profile.override, ringband.uuid
├── home/                 # Persistent XDG data & user files
├── molt-meta/            # Freedesktop Trash metadata
└── projects/             # Working files
```

---

## Visual Identity & Plymouth Boot Splash (`conure-plume`)

- **Palette:** Void Obsidian `#0b0e14`, Panel Slate `#121721`, Hairline `#1f2735`, Sun Yellow `#F5C400`, Text `#e6edf3`, Muted `#7d8590`, Alert `#ff5555`.
- **Typography:** `JetBrains Mono` (fallbacks: `IBM Plex Mono`, `DejaVu Sans Mono`).
- **Assets (`12.7 KiB` total, `< 200 KB` budget):** `branding/conure-emblem.svg`, `branding/conure-wordmark.svg`, optimized PNGs regenerated via `make generate-branding`.
- **Boot Splash:** `conure-plume` Plymouth theme (`archiso/airootfs/usr/share/plymouth/themes/conure-plume/`) enabled on **only** the default Live Cartridge entry and installed `hatch` systems; `hatch` installer boot modes stay verbose. Instant cut on exit via `plymouth-quit.service.d/10-instant-cut.conf`.
- **Desktop Theme (`etc/xdg/` + `etc/skel/.config/`):** Zero-animation Sway (`1px` sharp `#F5C400`/`#1f2735` borders), 26px Waybar (`sway/workspaces`, `cpu`, `memory`, `network`, `custom/perchguard`, `custom/nest`, `clock`), Wofi flat launcher (`Mod4+d`, `fuzzel` fallback `Mod4+Shift+d`), and opaque Foot terminal (`alpha=1.0`).
- **Preview / Verify:** `make check-branding`, `sudo make preview-plymouth`, `make test-vm`.

---

## Idle RAM Budget (< 1 GB Target)

Zero Electron/DE daemons, zero background file indexers, zero idle LLMs, zero Sway animations/blur/shadows/transparency, volatile journal capped at 32 MiB (`10-conureos-ram.conf`).

| Component | Target Idle RSS (MiB) | Notes |
| --- | ---: | --- |
| Linux kernel + `systemd` + `udev` + `dbus` | ~180 | 2026 Arch kernel with `ntsync` & `binder_linux` |
| `NetworkManager` + `iwd` | ~38 | Wi-Fi via `iwd` backend |
| `PipeWire` + `WirePlumber` | ~34 | Low-latency audio |
| `sway` + `swaybg` + `swayidle` + `seatd` | ~72 | Zero animations/blur/transparency |
| `waybar` (lean status modules) | ~42 | Calls `chirp status-json` |
| `foot` (single terminal) | ~26 | Server/direct lightweight Wayland terminal |
| `conure-nest` / `roost` / `chirp` (Rust) | ~16 | Static/stripped release binaries |
| Volatile `journald` cap + misc buffers | ~60 | Capped via `/etc/systemd/journald.conf.d/` |
| **Estimated Total Idle Desktop RSS** | **~468 MiB** | **~556 MiB headroom below the 1024 MiB ceiling** |

> **Idle RSS Verification Status:** The figures above are the **engineered budget target**, not a measured boot log. This repository was authored on a Linux Mint 22.3 host without `mkarchiso`, `pacman`, or `rustc`/`cargo` installed. On first boot of `./out/ConureOS-0.1-Plume-x86_64.iso`, run:
>
> ```bash
> sudo ./scripts/measure-idle-rss.sh --update-readme
> ```
>
> to record actual measured `free -m` / RSS totals directly into the log section below.

<!-- RSS_LOG_START -->
- **Measured Boot RSS:** _Pending first Arch-built ISO boot (run `scripts/measure-idle-rss.sh`)._
<!-- RSS_LOG_END -->

---

## Atomic Btrfs Rollback (`featherback` v2), Secure Boot (`talonlock`) & `roost-wizard`

- **Atomic Btrfs `ConureRoot` (`hatch` default, `--fs ext4` fallback):** Uses `@`, `@snapshots`, and `@var_log` subvolumes while keeping `ConureNest/` strictly separate so rollbacks never touch user apps, Flatpaks, or projects.
  ```bash
  featherback status
  sudo featherback rollback --dry-run
  sudo featherback rollback                 # Points next boot to ConureOS — Previous Snapshot
  sudo featherback rollback --swap-subvol   # Atomic @ subvolume swap
  ```
- **Secure Boot (`talonlock` + `95-talonlock.hook`):** Dual-boot cleanly with Windows 11 by enrolling keys alongside Microsoft keys (`sbctl enroll-keys -m -f`).
  ```bash
  talonlock status
  sudo talonlock enroll    # Requires UEFI Setup Mode
  sudo talonlock sign-all
  sudo talonlock disable   # Disables auto-sign hook via unleash
  ```
- **First-Boot Wizard (`roost-wizard`):** Runs inside `foot` only until `~/.config/conureos/firstboot.done` is created (0 MB idle RAM afterward). Re-run anytime with `roost-wizard --force` or inspect via `roost-wizard --dry-run`.

---

## Reproducible GitHub Actions ISO Build

Push to `main` / tag `v*`, or manually trigger **Build ConureOS ISO** (`.github/workflows/build-iso.yml`) in GitHub Actions. It builds inside a privileged `archlinux:latest` container and uploads `out/ConureOS-0.1-Plume-x86_64.iso` and `.sha256` as workflow artifacts (and attaches them to Releases on `v*` tags).

See [docs/BENCHMARKS.md](docs/BENCHMARKS.md) for the hardware validation and benchmark template.

---

## Building on Arch Linux

Prerequisites on an `x86_64` Arch Linux host:

```bash
sudo pacman -S --needed archiso rust cargo base-devel squashfs-tools libisoburn jq zstd nftables
```

Build and verify:

```bash
make check        # Validate scripts, configs, nftables, TOML, JSON, units
make build-rust   # Compile rust-userland/ in release mode (stripped, LTO)
sudo make build-iso  # Produce ./out/ConureOS-0.1-Plume-x86_64.iso + .sha256
make verify-iso   # Verify SHA-256 checksum and ISO metadata
```

For future `aarch64` (**v0.2 "Talon"**):

```bash
./scripts/build-iso.sh --arch aarch64 --check-only
```

---

## Security Pack & `unleash` Override

Every security layer ships **enabled by default** and is engineered **never to trap or block user applications**. If any layer interferes with a workflow, disable it cleanly with warning-gated confirmation via `unleash`:

```bash
unleash status
sudo unleash off perchguard          # Prompts for confirmation phrase
sudo unleash temp-off perchguard 30  # Temporary 30-minute override
sudo unleash on perchguard           # Re-enable immediately
sudo unleash reset                   # Restore all default protections
```

Valid `<layer>` values: see [docs/SECURITY.md](docs/SECURITY.md) (`perchguard`, `eggshell`, `ringband`, `featherback`, `talonlock`, `beakcheck`, `wingman`). Also see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/FLIGHTDRIVE.md](docs/FLIGHTDRIVE.md), and [docs/BENCHMARKS.md](docs/BENCHMARKS.md).
