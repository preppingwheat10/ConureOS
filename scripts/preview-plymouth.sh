#!/usr/bin/env bash
set -euo pipefail

# ConureOS conure-plume Plymouth Theme Preview & Boot Verification Helper
# Modes:
#   --check       Validate theme files, asset budget (<200 KB), and boot flags
#   --plymouthd   Install temporarily & run live plymouthd preview (requires root + DRM/FB)
#   --vm          Boot ./out/ConureOS-0.1-Plume-x86_64.iso in QEMU to verify splash exit

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
THEME_SRC="${REPO_ROOT}/archiso/airootfs/usr/share/plymouth/themes/conure-plume"
THEME_DST="/usr/share/plymouth/themes/conure-plume"
BRANDING_DIR="${REPO_ROOT}/branding"
ISO_PATH="${REPO_ROOT}/out/ConureOS-0.1-Plume-x86_64.iso"
DURATION=4
MODE="check"

usage() {
    cat <<'EOF'
Usage: preview-plymouth.sh [--check | --plymouthd | --vm] [--duration <sec>] [--iso <path>]
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --check)
            MODE="check"
            shift
            ;;
        --plymouthd)
            MODE="plymouthd"
            shift
            ;;
        --vm)
            MODE="vm"
            shift
            ;;
        --duration)
            DURATION="${2:-4}"
            shift 2
            ;;
        --iso)
            ISO_PATH="${2:-}"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "ERROR: Unknown option: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

check_assets() {
    local req=(conure-plume.plymouth conure-plume.script emblem.png wordmark.png progress-bg.png progress-bar.png)
    for f in "${req[@]}"; do
        if [[ ! -f "${THEME_SRC}/${f}" ]]; then
            echo "FAIL: missing ${THEME_SRC}/${f}" >&2
            exit 1
        fi
    done

    local total_bytes
    total_bytes="$(find "${BRANDING_DIR}" "${THEME_SRC}" -type f \( -name '*.svg' -o -name '*.png' \) -printf '%s\n' | awk '{sum+=$1} END {print sum+0}')"
    local max_bytes=$((200 * 1024))
    echo "OK:   branding + conure-plume assets = ${total_bytes} bytes (limit: ${max_bytes} bytes)"
    if (( total_bytes >= max_bytes )); then
        echo "FAIL: total visual asset size exceeds 200 KB limit" >&2
        exit 1
    fi

    # Verify Plymouth splash wired ONLY to Live Cartridge (not Hatch install entries)
    if ! grep -q 'splash' "${REPO_ROOT}/archiso/efiboot/loader/entries/01-conure-live.conf"; then
        echo "FAIL: 01-conure-live.conf missing splash flag" >&2
        exit 1
    fi
    if grep -q 'splash' "${REPO_ROOT}/archiso/efiboot/loader/entries/02-conure-hatch-partition.conf" \
       || grep -q 'splash' "${REPO_ROOT}/archiso/efiboot/loader/entries/03-conure-hatch-wipe.conf"; then
        echo "FAIL: Hatch install entries must keep verbose console output (no splash)" >&2
        exit 1
    fi
    echo "OK:   Live Cartridge has Plymouth splash; Hatch install entries remain verbose"
}

case "${MODE}" in
    check)
        check_assets
        echo "OK:   conure-plume theme check passed."
        ;;
    plymouthd)
        check_assets
        if [[ "${EUID}" -ne 0 ]]; then
            echo "ERROR: --plymouthd preview requires root privileges." >&2
            exit 2
        fi
        mkdir -p "${THEME_DST}"
        cp -f "${THEME_SRC}/"* "${THEME_DST}/"
        if command -v plymouth-set-default-theme >/dev/null 2>&1; then
            plymouth-set-default-theme conure-plume
        fi
        plymouthd --mode=boot --pid-file=/run/plymouth-preview.pid
        plymouth --show-splash
        for pct in 0.15 0.35 0.55 0.78 1.00; do
            plymouth update --status="Starting ConureOS v0.1 Plume..."
            plymouth --ping >/dev/null 2>&1 || true
            sleep "$(awk -v d="${DURATION}" 'BEGIN {printf "%.2f", d/5}')"
        done
        plymouth quit
        rm -f /run/plymouth-preview.pid
        echo "OK:   plymouthd preview exited cleanly (instant cut)."
        ;;
    vm)
        check_assets
        if ! command -v qemu-system-x86_64 >/dev/null 2>&1; then
            echo "ERROR: qemu-system-x86_64 not installed." >&2
            exit 2
        fi
        if [[ ! -f "${ISO_PATH}" ]]; then
            echo "ERROR: ISO not found at ${ISO_PATH}. Build it on Arch Linux with: sudo make build-iso" >&2
            exit 2
        fi
        exec qemu-system-x86_64 \
            -m 2048 \
            -smp 2 \
            -vga virtio \
            -cdrom "${ISO_PATH}" \
            -boot d \
            -display gtk
        ;;
esac
