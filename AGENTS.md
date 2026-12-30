# Repository rules

## Scope and protected behavior

- Keep `rust-userland/crates/conure-hal` pure `std`; do not add external crates to its dependencies.
- Preserve the installed tool names under `archiso/airootfs/usr/local/bin/`: `hatch`, `cage`, `perch-sync`, `conure-sense`, `beak-sync`, `ringband`, `featherback`, `beakcheck`, `wingman`, and `unleash`.
- Preserve the existing early-boot fixes: `10-conureos-plymouth.conf`, `10-hatch-guard.conf`, `10-conureos-wheel`, the LUKS2 `encrypt` hook ordering in `hatch`, and `splash` only on Live Cartridge boot entries.
- Do not change existing kernel modules, `hatch` or partitioning logic, `unleash` or security scripts, or the `conure-plume` visual identity unless the user explicitly requests that change.
- Keep `conure-plume` at `#0b0e14` background, `#F5C400` Sun Yellow, `#1f2735` borders, and JetBrains Mono. Use zero animations, blur, or shadows.

## Licensing and branding

- License source code under `GPL-3.0-only`. Add `SPDX-License-Identifier: GPL-3.0-only` headers to new source files.
- Keep trademark and branding terms in `TRADEMARKS.md`, separate from the GPL license grant.
- Attribute the project creator as Aditya Ghosh in the root `AUTHORS` and `CREDITS` files.

## Build and verification

- Run `./scripts/verify-repo.sh` after repository changes. For build changes, also use the relevant Makefile checks and ISO verification targets.
- Keep generated ISO files and checksums in `out/`; publish them only after all verification steps pass.
