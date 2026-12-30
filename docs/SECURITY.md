# ConureOS Security Pack & `unleash` Override Policy

ConureOS enables practical, default-on security hardening designed with one core rule: **security must never permanently trap or break user applications.**

## Security Layers

| Layer | Implementation | Default | Behavior |
| --- | --- | --- | --- |
| `perchguard` | `/etc/nftables.d/perchguard.nft` + `perchguard.service` | ON | Default-deny inbound `nftables` firewall; allows loopback (`lo`), ICMP/ICMPv6, established/related traffic, DHCP client replies, and `waydroid0` container bridge/NAT. |
| `eggshell` | Integrated into `hatch` | Optional | LUKS2 encryption with `argon2id` KDF for `ConureRoot` and/or `ConureNest/` during install. |
| `ringband` | `/usr/local/bin/ringband` | ON | UUID trust pinning stored at `/mnt/nest/config/ringband.uuid` to detect unexpected `ConureNest/` swap/spoofing. |
| `featherback` | `/usr/local/bin/featherback` + pacman hook | ON | Checks failed systemd units, takes read-only Btrfs snapshots under `/.snapshots/` (keeps last 5), updates fallback boot entry (`ConureOS — Previous Snapshot`), and exposes `featherback rollback`. Gracefully skips Btrfs on `ext4`/Live Cartridge. |
| `talonlock` | `/usr/local/bin/talonlock` + `95-talonlock.hook` | Optional | Secure Boot key enrollment (`sbctl enroll-keys -m -f` for Windows 11 dual-boot) and post-transaction auto-signing when `/usr/share/secureboot/keys` exists. |
| `beakcheck` | `/usr/local/bin/beakcheck` + weekly timer | ON | Refreshes `fwupd` LVFS metadata and stages update reports only — **never flashes UEFI unattended**. |
| `wingman` | `/usr/local/bin/wingman` + `99-wingman.rules` | ON | `udev` hotplug quirk watcher handling USB HID/audio autosuspend exclusions, Thunderbolt logs, and DRM hotplug events. |

## `unleash` — Warning-Gated Unified Override CLI

If any security layer interferes with a legitimate application (for example, LAN debugging blocked by `perchguard`, cloning `ConureNest/` to a new drive tripping `ringband`, or emergency package recovery past `featherback`):

```bash
unleash status                      # Inspect all layers and active overrides
sudo unleash off <layer>            # Disable cleanly (requires confirmation phrase)
sudo unleash temp-off <layer> <min> # Time-boxed override with automatic log entry
sudo unleash on <layer>             # Re-enable layer immediately
sudo unleash reset                  # Restore defaults for every layer
```

Valid `<layer>` values: `perchguard`, `eggshell`, `ringband`, `featherback`, `talonlock`, `beakcheck`, `wingman`.

Every override requires typing `I understand the risk` (or passing `--yes-i-know` in automation), persists to `/etc/conureos/unleash.state`, logs to the system journal via `logger`, and surfaces immediately in `conure-sense` and `chirp status-json`.
