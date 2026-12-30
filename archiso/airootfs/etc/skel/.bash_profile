# ConureOS login profile: launch zero-animation Sway on tty1 when not running Hatch
if [[ -f "${HOME}/.bashrc" ]]; then
    # shellcheck source=/dev/null
    source "${HOME}/.bashrc"
fi

if [[ -z "${WAYLAND_DISPLAY:-}" && "${XDG_VTNR:-0}" -eq 1 ]]; then
    if ! grep -qwE 'os_install=(partition|wipe)' /proc/cmdline 2>/dev/null; then
        export FLATPAK_USER_DIR=/mnt/nest/apps/flatpak
        export CONURE_NEST_DIR=/mnt/nest
        exec sway
    fi
fi
