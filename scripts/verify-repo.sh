#!/usr/bin/env bash
set -euo pipefail

# ConureOS Repository Integrity Verifier
# Checks shell syntax, strict mode, zero TODO/stub markers, TOML/JSON syntax,
# nftables ruleset validity (when permitted), systemd unit headers, and naming hygiene.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

ERRORS=0
WARNINGS=0

fail() {
    echo "FAIL: $1" >&2
    ERRORS=$((ERRORS + 1))
}

warn() {
    echo "WARN: $1" >&2
    WARNINGS=$((WARNINGS + 1))
}

ok() {
    echo "OK:   $1"
}

echo "==> Verifying ConureOS repository at ${REPO_ROOT}"

# 1. Check required shell scripts (bash -n + set -euo pipefail)
SHELL_FILES=()
while IFS= read -r -d '' f; do
    SHELL_FILES+=("$f")
done < <(find "${REPO_ROOT}/scripts" "${REPO_ROOT}/archiso/airootfs/usr/local/bin" -type f -print0 2>/dev/null)
SHELL_FILES+=("${REPO_ROOT}/archiso/profiledef.sh")

for sf in "${SHELL_FILES[@]}"; do
    [[ -f "$sf" ]] || continue
    [[ "$sf" == *.py || "$sf" == *.pyc || "$sf" == *__pycache__* ]] && continue
    rel="${sf#"${REPO_ROOT}/"}"
    # ELF executables may be staged here by build-rust; they are not shell scripts.
    magic=""
    if IFS= read -r -N 4 magic < "$sf" && [[ "$magic" == $'\x7fELF' ]]; then
        ok "ELF binary skipped: ${rel}"
        continue
    fi
    if bash -n "$sf"; then
        ok "bash -n ${rel}"
    else
        fail "bash syntax error in ${rel}"
    fi

    # Skip profiledef.sh for strict-mode check (sourced by mkarchiso)
    if [[ "$(basename "$sf")" != "profiledef.sh" ]]; then
        if ! grep -qE '^set -euo pipefail$' "$sf"; then
            fail "Missing 'set -euo pipefail' in ${rel}"
        fi
        if [[ ! -x "$sf" ]]; then
            warn "Script not executable: ${rel}"
        fi
    fi
done

# 2. Check for TODO / stub / placeholder markers in code & configs
STUB_HITS="$(grep -rnE --exclude='verify-repo.sh' --exclude-dir='target' '(# TODO|// TODO|TODO:|FIXME:|unimplemented!\(|todo!\()' \
    "${REPO_ROOT}/scripts" \
    "${REPO_ROOT}/archiso" \
    "${REPO_ROOT}/rust-userland" 2>/dev/null || true)"
if [[ -n "${STUB_HITS}" ]]; then
    fail "Found stub/TODO markers:"
    echo "${STUB_HITS}" >&2
else
    ok "Zero TODO/FIXME/unimplemented!/todo! markers found"
fi

# 3. Validate TOML & JSON files via Python 3
python3 - "${REPO_ROOT}" <<'PY' || fail "TOML/JSON validation failed"
import json, pathlib, sys, tomllib

root = pathlib.Path(sys.argv[1])
def source_files(suffix):
    return sorted(
        path for path in root.rglob(f"*{suffix}")
        if "target" not in path.relative_to(root).parts
    )

toml_files = source_files(".toml")
if not toml_files:
    print("FAIL: No TOML files found", file=sys.stderr)
    sys.exit(1)

for tf in toml_files:
    with tf.open("rb") as fh:
        tomllib.load(fh)
    print(f"OK:   TOML {tf.relative_to(root)}")

for jf in source_files(".json"):
    with jf.open("r", encoding="utf-8") as fh:
        json.load(fh)
    print(f"OK:   JSON {jf.relative_to(root)}")
PY

# 4. Validate required Rust crates exist
EXPECTED_CRATES=(conure-hal nestkeeper plumage molt wingspan roost chirp)
for crate in "${EXPECTED_CRATES[@]}"; do
    manifest="${REPO_ROOT}/rust-userland/crates/${crate}/Cargo.toml"
    if [[ -f "${manifest}" ]]; then
        ok "Rust crate manifest: ${crate}"
    else
        fail "Missing Rust crate manifest: ${manifest}"
    fi
done

# 5. Validate systemd unit files have required sections
UNIT_COUNT=0
while IFS= read -r -d '' unit; do
    UNIT_COUNT=$((UNIT_COUNT + 1))
    rel="${unit#"${REPO_ROOT}/"}"
    if ! grep -q '^\[Unit\]' "${unit}"; then
        fail "Missing [Unit] section in ${rel}"
    fi
    if [[ "${unit}" == *.service ]] && ! grep -q '^\[Service\]' "${unit}"; then
        fail "Missing [Service] section in ${rel}"
    fi
    if [[ "${unit}" == *.timer ]] && ! grep -q '^\[Timer\]' "${unit}"; then
        fail "Missing [Timer] section in ${rel}"
    fi
done < <(find "${REPO_ROOT}/archiso/airootfs/etc/systemd/system" -maxdepth 1 \( -name '*.service' -o -name '*.timer' \) -print0)
ok "Validated ${UNIT_COUNT} systemd unit/timer files"

# 6. Check nftables ruleset syntax (best effort without CAP_NET_ADMIN)
PERCHGUARD_NFT="${REPO_ROOT}/archiso/airootfs/etc/nftables.d/perchguard.nft"
if [[ -f "${PERCHGUARD_NFT}" ]]; then
    if command -v nft >/dev/null 2>&1; then
        if nft_err="$(nft -c -f "${PERCHGUARD_NFT}" 2>&1)"; then
            ok "nft -c -f perchguard.nft"
        else
            if echo "${nft_err}" | grep -qiE 'operation not permitted|permission denied|netlink|cache'; then
                warn "nft -c requires netlink privileges in this sandbox; checked structure instead"
            else
                fail "nftables syntax error in perchguard.nft: ${nft_err}"
            fi
        fi
    else
        warn "nft binary not installed; skipping syntax check"
    fi
    for token in 'table inet perchguard' 'policy drop' 'iifname "lo"' 'waydroid0'; do
        if ! grep -qF "${token}" "${PERCHGUARD_NFT}"; then
            fail "perchguard.nft missing expected directive: ${token}"
        fi
    done
    ok "perchguard.nft structural directives verified"
else
    fail "Missing ${PERCHGUARD_NFT}"
fi

# 7. Check required boot modes across systemd-boot, GRUB, and Syslinux
for pattern in 'archisobasedir=arch copytoram' 'os_install=partition' 'os_install=wipe'; do
    for cfg in \
        "${REPO_ROOT}/archiso/efiboot/loader/entries" \
        "${REPO_ROOT}/archiso/grub/grub.cfg" \
        "${REPO_ROOT}/archiso/syslinux/archiso_sys-linux.cfg"; do
        if ! grep -rqF "${pattern}" "${cfg}"; then
            fail "Missing boot flag '${pattern}' in ${cfg#"${REPO_ROOT}/"}"
        fi
    done
done
ok "All 3 boot modes verified across efiboot, GRUB, and Syslinux"

# 8. Check autoload kernel modules
MODCONF="${REPO_ROOT}/archiso/airootfs/etc/modules-load.d/conureos.conf"
if [[ -f "${MODCONF}" ]] && grep -qx 'ntsync' "${MODCONF}" && grep -qx 'binder_linux' "${MODCONF}"; then
    ok "Kernel module autoload verified (ntsync, binder_linux)"
else
    fail "modules-load.d/conureos.conf missing ntsync or binder_linux"
fi

# 9. Verify zero third-party borrowed namespace references
BAD_NS="$(grep -rnE --exclude='verify-repo.sh' '\b(WildOS|wildos|AeroNest|aeronest|TalonOS)\b' \
    "${REPO_ROOT}/archiso" \
    "${REPO_ROOT}/rust-userland" \
    "${REPO_ROOT}/scripts" 2>/dev/null || true)"
if [[ -n "${BAD_NS}" ]]; then
    fail "Found disallowed third-party namespace reference:"
    echo "${BAD_NS}" >&2
else
    ok "ConureOS namespace purity verified"
fi

echo "==> Verification summary: ${ERRORS} error(s), ${WARNINGS} warning(s)"
if [[ "${ERRORS}" -gt 0 ]]; then
    exit 1
fi
