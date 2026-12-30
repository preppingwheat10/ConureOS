# ConureOS v0.1 "Plume" — System Architecture

ConureOS separates an **immutable, minimal OS core (`ConureRoot`)** from a **portable, persistent user workspace (`ConureNest/`)**. All user-space tooling is compiled as lean, stripped Rust binaries or strict POSIX/Bash scripts (`set -euo pipefail`) to stay strictly under **1 GB idle RAM**.

```mermaid
flowchart TD
    FW["UEFI / BIOS Bootloader"] --> MODE{"Kernel Cmdline Flag"}
    MODE -->|"default"| LIVE["Live Cartridge (copytoram)"]
    MODE -->|"os_install=partition"| HP["Hatch: Partition / Co-Install"]
    MODE -->|"os_install=wipe"| HW["Hatch: Wipe Entire Disk"]
    LIVE --> SYS["systemd + Modules (ntsync, binder_linux)"]
    HP --> HATCH["hatch (+ optional eggshell LUKS2)"]
    HW --> HATCH
    SYS --> NEST["conure-nest.service -> nestkeeper"]
    NEST --> RING["ringband UUID Trust Pinning"]
    RING --> MNT["/mnt/nest (ConureNest/) + /run/conure-nest.json"]
    SYS --> SEC["perchguard / wingman / beakcheck / featherback"]
    SYS --> SWAY["Sway (0 animations) + foot + waybar + roost/chirp"]
    SWAY --> CANOPY["Canopy: cage / beak-sync (Flatpak, AppImage, Bottles, Waydroid, Darling)"]
    CANOPY --> MNT
```

`roost-gui` is an on-demand Wayland application available from the desktop launcher and `Mod4+Shift+r`. Feather Mode's labwc session is not included in the current package set; when labwc is packaged, its session should keep the Plume palette (`#0b0e14` background, `#F5C400` accents, `#1f2735` borders) with zero animations, blur, or shadows.

## Immutable Core + Persistent `ConureNest/`

1. **`ConureRoot`**: Live SquashFS image (copied to RAM on boot via `copytoram`) or clean installed root partition labeled `ConureRoot`.
2. **`ConureNest/`**: Bind-mounted at `/mnt/nest` on every boot by `conure-nest.service` invoking `nestkeeper`. Runtime state is atomically emitted to `/run/conure-nest.json`.
3. **App Isolation Without Lock-In**: Flatpaks (`FLATPAK_USER_DIR=/mnt/nest/apps/flatpak`), AppImages/portable binaries (`/mnt/nest/apps/payloads`), and Canopy compatibility layers (`bottles`, `waydroid`, `darling`) persist cleanly across OS upgrades or `FlightDrive` swaps.

## Hardware Abstraction & `aarch64` Seam (`conure-hal`)

Version 0.1 **"Plume"** targets `x86_64`. All architecture-sensitive logic in `rust-userland/` goes through the `conure-hal` crate traits:

- `ArchProvider` — CPU topology, vendor microcode detection (`amd-ucode`/`intel-ucode` on `x86_64`; Device Tree `/proc/device-tree/model` on `aarch64`), firmware type (UEFI/BIOS/U-Boot), and native kernel feature probes (`ntsync`, `binder_linux`).
- `MemoryProbe` — Reads `/proc/meminfo` and computes active RAM usage against the 1024 MiB idle ceiling.
- `StorageProbe` — Resolves block devices, labels (`ConureRoot`, `ConureNest`), and `/run/conure-nest.json`.
- `ThermalProbe` — Reads `/sys/class/thermal` consistently across ACPI and DT-based SoCs.

This cleanly enables **v0.2 "Talon" (`aarch64`)** without rewriting any userland daemon or CLI.
