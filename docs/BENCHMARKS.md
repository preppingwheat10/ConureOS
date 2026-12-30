# ConureOS v0.1.5 "Plume" — Hardware Validation & Benchmark Matrix

Template for recording real-hardware measurements after first boot of `ConureOS-0.1-Plume-x86_64.iso`. Run `sudo ./scripts/measure-idle-rss.sh --update-readme` on a clean idle Sway desktop to populate actual RSS figures.

> **Status:** Pending first Arch Linux / GitHub Actions ISO build and bare-metal boot.

## 1. Boot Time & Idle RAM Matrix

| Test Rig | CPU / RAM | Boot Mode | BIOS-to-Sway (s) | Idle RAM (`measure-idle-rss.sh`) | Under 1024 MiB? | Plymouth Instant Cut? | Notes |
| --- | --- | --- | :---: | :---: | :---: | :---: | --- |
| Intel Laptop (template) | _e.g. i5-1240P / 16G_ | Live Cartridge (`copytoram`) | _TBD_ | _TBD MiB_ | _TBD_ | _TBD_ | _TBD_ |
| AMD Laptop (template) | _e.g. Ryzen 7 7840U / 16G_ | Installed Btrfs | _TBD_ | _TBD MiB_ | _TBD_ | _TBD_ | _TBD_ |
| NVIDIA Desktop (template) | _e.g. RTX 4070 / 32G_ | Installed Btrfs | _TBD_ | _TBD MiB_ | _TBD_ | _TBD_ | _TBD_ |

## 2. Subsystem Compatibility Matrix (Intel / AMD / NVIDIA)

| Hardware Class | GPU / Mesa / Vulkan | Wi-Fi (`iwd` / NM) | Audio (`PipeWire`) | Suspend / Resume (`s2idle`/S3) | Hotplug (`wingman`) | Notes |
| --- | :---: | :---: | :---: | :---: | :---: | --- |
| Intel (i915 / Xe) | _TBD_ | _TBD_ | _TBD_ | _TBD_ | _TBD_ | _TBD_ |
| AMD (amdgpu) | _TBD_ | _TBD_ | _TBD_ | _TBD_ | _TBD_ | _TBD_ |
| NVIDIA (nouveau / proprietary) | _TBD_ | _TBD_ | _TBD_ | _TBD_ | _TBD_ | _TBD_ |

## 3. Installer (`hatch`), Atomic Rollback & Secure Boot Matrix

| Scenario | Command / Flag | Booted Cleanly? | `ConureNest/` Preserved? | Rollback / Dual-Boot Verified? | Notes |
| --- | --- | :---: | :---: | :---: | --- |
| `ext4` fallback install | `hatch --mode wipe --fs ext4` | _TBD_ | _TBD_ | N/A (`ext4` metadata only) | _TBD_ |
| Atomic Btrfs install | `hatch --mode wipe --fs btrfs` | _TBD_ | _TBD_ | _TBD (`featherback rollback`)_ | _TBD_ |
| Atomic Btrfs + `eggshell` LUKS2 | `hatch --mode wipe --fs btrfs --eggshell` | _TBD_ | _TBD_ | _TBD_ | _TBD_ |
| `talonlock` + Windows 11 dual-boot | `hatch --mode partition --secure-boot` | _TBD_ | _TBD_ | _TBD (SB enabled in UEFI)_ | _TBD_ |
