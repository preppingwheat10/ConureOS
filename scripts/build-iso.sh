#!/usr/bin/env bash
set -euo pipefail

# ConureOS ISO Builder — produces ./out/ConureOS-0.1-Plume-x86_64.iso (+ .sha256)
# Supports future aarch64 (v0.2 "Talon") via --arch aarch64 seam.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

ARCH="x86_64"
VERSION="0.1"
CODENAME="Plume"
OUT_DIR="${REPO_ROOT}/out"
WORK_DIR="${REPO_ROOT}/work"
SKIP_RUST=0
CHECK_ONLY=0
CLEAN_WORK=0

RUST_BINS=(nestkeeper plumage molt wingspan roost chirp roost-gui)

usage() {
    cat <<'EOF'
Usage: build-iso.sh [OPTIONS]

Options:
  --arch <x86_64|aarch64>   Target architecture (default: x86_64)
  --out-dir <path>          Output directory for ISO and .sha256 (default: ./out)
  --work-dir <path>         Temporary mkarchiso work directory (default: ./work)
  --skip-rust               Skip cargo build and expect pre-staged Rust binaries
  --check-only              Validate prerequisites and layout without running mkarchiso
  --clean-work              Remove work directory after successful build
  -h, --help                Show this help text
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --arch)
            ARCH="${2:-}"
            shift 2
            ;;
        --out-dir)
            OUT_DIR="${2:-}"
            shift 2
            ;;
        --work-dir)
            WORK_DIR="${2:-}"
            shift 2
            ;;
        --skip-rust)
            SKIP_RUST=1
            shift
            ;;
        --check-only)
            CHECK_ONLY=1
            shift
            ;;
        --clean-work)
            CLEAN_WORK=1
            shift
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

case "${ARCH}" in
    x86_64)
        CODENAME="Plume"
        RUST_TARGET="x86_64-unknown-linux-gnu"
        ;;
    aarch64)
        VERSION="0.2"
        CODENAME="Talon"
        RUST_TARGET="aarch64-unknown-linux-gnu"
        ;;
    *)
        echo "ERROR: Unsupported architecture '${ARCH}'. Expected x86_64 or aarch64." >&2
        exit 1
        ;;
esac

ISO_FILENAME="ConureOS-${VERSION}-${CODENAME}-${ARCH}.iso"
AIROOTFS_BIN="${REPO_ROOT}/archiso/airootfs/usr/local/bin"

echo "==> ConureOS v${VERSION} \"${CODENAME}\" (${ARCH}) build pipeline"
"${SCRIPT_DIR}/verify-repo.sh"

if [[ "${ARCH}" == "aarch64" && "${CHECK_ONLY}" -eq 0 ]]; then
    echo "NOTE: aarch64 (v0.2 Talon) requires an Arch Linux ARM (ALARM) profile overlay." >&2
    echo "      Rust workspace supports --target ${RUST_TARGET} via conure-hal today." >&2
fi

if [[ "${CHECK_ONLY}" -eq 1 ]]; then
    echo "==> Check-only mode passed for ${ARCH} (Rust target: ${RUST_TARGET})."
    exit 0
fi

if ! command -v mkarchiso >/dev/null 2>&1; then
    echo "ERROR: 'mkarchiso' not found. Run this build on Arch Linux with: sudo pacman -S archiso" >&2
    exit 2
fi

if [[ "${EUID}" -ne 0 ]]; then
    echo "ERROR: mkarchiso requires root privileges. Re-run with sudo." >&2
    exit 2
fi

if [[ "${SKIP_RUST}" -eq 0 ]]; then
    if ! command -v cargo >/dev/null 2>&1; then
        echo "ERROR: 'cargo' not found. Install Rust toolchain or pass --skip-rust." >&2
        exit 2
    fi
    echo "==> Building rust-userland workspace for ${RUST_TARGET} (--release)"
    if [[ "$(uname -m)" == "${ARCH}" ]]; then
        (cd "${REPO_ROOT}/rust-userland" && cargo build --release --workspace)
        RELEASE_DIR="${REPO_ROOT}/rust-userland/target/release"
    else
        (cd "${REPO_ROOT}/rust-userland" && cargo build --release --workspace --target "${RUST_TARGET}")
        RELEASE_DIR="${REPO_ROOT}/rust-userland/target/${RUST_TARGET}/release"
    fi

    mkdir -p "${AIROOTFS_BIN}"
    for bin in "${RUST_BINS[@]}"; do
        install -m 0755 "${RELEASE_DIR}/${bin}" "${AIROOTFS_BIN}/${bin}"
    done
else
    echo "==> Skipping Rust build (--skip-rust); checking pre-staged binaries"
    for bin in "${RUST_BINS[@]}"; do
        if [[ ! -x "${AIROOTFS_BIN}/${bin}" ]]; then
            echo "ERROR: Missing pre-staged binary: ${AIROOTFS_BIN}/${bin}" >&2
            exit 2
        fi
    done
fi

mkdir -p "${OUT_DIR}" "${WORK_DIR}"
rm -rf "${WORK_DIR:?}/"*

echo "==> Running mkarchiso -> ${OUT_DIR}/${ISO_FILENAME}"
mkarchiso -v -w "${WORK_DIR}" -o "${OUT_DIR}" "${REPO_ROOT}/archiso"

PRODUCED_ISO="$(find "${OUT_DIR}" -maxdepth 1 -type f -name "ConureOS-${VERSION}-${CODENAME}-*-${ARCH}.iso" -printf '%T@ %p\n' | sort -nr | head -n1 | cut -d' ' -f2-)"
if [[ -z "${PRODUCED_ISO}" ]]; then
    PRODUCED_ISO="$(find "${OUT_DIR}" -maxdepth 1 -type f -name "*.iso" -printf '%T@ %p\n' | sort -nr | head -n1 | cut -d' ' -f2-)"
fi

if [[ -z "${PRODUCED_ISO}" || ! -f "${PRODUCED_ISO}" ]]; then
    echo "ERROR: mkarchiso did not emit an ISO file in ${OUT_DIR}." >&2
    exit 3
fi

FINAL_ISO="${OUT_DIR}/${ISO_FILENAME}"
if [[ "${PRODUCED_ISO}" != "${FINAL_ISO}" ]]; then
    mv -f "${PRODUCED_ISO}" "${FINAL_ISO}"
fi

(cd "${OUT_DIR}" && sha256sum "${ISO_FILENAME}" > "${ISO_FILENAME}.sha256")
echo "==> Verifying SHA-256 checksum"
(cd "${OUT_DIR}" && sha256sum -c "${ISO_FILENAME}.sha256")

ISO_SIZE_MB="$(du -m "${FINAL_ISO}" | awk '{print $1}')"
echo "==> Build complete: ${FINAL_ISO} (${ISO_SIZE_MB} MiB)"
echo "==> Checksum file:  ${FINAL_ISO}.sha256"

if [[ "${CLEAN_WORK}" -eq 1 ]]; then
    rm -rf "${WORK_DIR}"
    echo "==> Cleaned work directory: ${WORK_DIR}"
fi
