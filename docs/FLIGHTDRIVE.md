# `FlightDrive` — Recommended Boot Medium Guide

ConureOS uses **`FlightDrive`** (a fast USB 3.2+ flash drive or internal/external NVMe/SATA SSD) rather than constraining itself to legacy 4.3 GB DVD-R limits. Even so, the base SquashFS image stays lean with `zstd -Xcompression-level 19`.

## Writing the ISO to a `FlightDrive`

After building `./out/ConureOS-0.1-Plume-x86_64.iso` and verifying `.sha256`:

```bash
sha256sum -c out/ConureOS-0.1-Plume-x86_64.iso.sha256
lsblk -o NAME,SIZE,TRAN,MODEL,LABEL
sudo dd if=out/ConureOS-0.1-Plume-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync
sync
```

Replace `/dev/sdX` carefully with your target `FlightDrive` block device.

## Recommended Partition Layout (`hatch`)

| Partition | Label | Filesystem | Purpose |
| --- | --- | --- | --- |
| `p1` (512 MiB) | `CONURE_ESP` | FAT32 | UEFI System Partition (`systemd-boot`) |
| `p2` (24–64 GiB) | `ConureRoot` | ext4 (or LUKS2 via `eggshell`) | Immutable/managed OS root |
| `p3` (remaining) | `ConureNest` | ext4 (or LUKS2 via `eggshell`) | Persistent workspace bind-mounted at `/mnt/nest` |

In **Live Cartridge** mode (`copytoram`), ConureOS automatically searches for an existing `ConureNest` partition (or `/mnt/nest` directory), validates its UUID via `ringband`, and mounts it for seamless daily-driver continuity.
