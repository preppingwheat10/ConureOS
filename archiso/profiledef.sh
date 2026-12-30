#!/usr/bin/env bash
# shellcheck disable=SC2034

iso_name="ConureOS-0.1-Plume"
iso_label="CONURE_01"
iso_publisher="ConureOS Project <https://conureos.local>"
iso_application="ConureOS v0.1 Plume Live Cartridge (FlightDrive)"
iso_version="0.1"
install_dir="arch"
buildmodes=('iso')
bootmodes=(
    'bios.syslinux.mbr'
    'bios.syslinux.eltorito'
    'uefi-x64.systemd-boot.esp'
    'uefi-x64.systemd-boot.eltorito'
)
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '19' '-b' '1M')
bootstrap_tarball_compression=('zstd' '-c' '-T0' '--auto-threads=logical' '--long' '-19')

file_permissions=(
    ["/etc/shadow"]="0:0:400"
    ["/etc/gshadow"]="0:0:400"
    ["/root"]="0:0:750"
    ["/etc/nftables.conf"]="0:0:640"
    ["/etc/nftables.d/perchguard.nft"]="0:0:640"
    ["/etc/conureos/profile.def"]="0:0:644"
    ["/etc/conureos/unleash.state.default"]="0:0:644"
    ["/etc/plymouth/plymouthd.conf"]="0:0:644"
    ["/etc/mkinitcpio.conf.d/10-conureos-plymouth.conf"]="0:0:644"
    ["/etc/sudoers.d/10-conureos-wheel"]="0:0:440"
    ["/usr/share/plymouth/themes/conure-plume/conure-plume.plymouth"]="0:0:644"
    ["/usr/share/plymouth/themes/conure-plume/conure-plume.script"]="0:0:644"
    ["/usr/local/bin/perch-sync"]="0:0:755"
    ["/usr/local/bin/conure-sense"]="0:0:755"
    ["/usr/local/bin/hatch"]="0:0:755"
    ["/usr/local/bin/cage"]="0:0:755"
    ["/usr/local/bin/beak-sync"]="0:0:755"
    ["/usr/local/bin/ringband"]="0:0:755"
    ["/usr/local/bin/featherback"]="0:0:755"
    ["/usr/local/bin/talonlock"]="0:0:755"
    ["/usr/local/bin/beakcheck"]="0:0:755"
    ["/usr/local/bin/wingman"]="0:0:755"
    ["/usr/local/bin/unleash"]="0:0:755"
    ["/usr/local/bin/nestkeeper"]="0:0:755"
    ["/usr/local/bin/plumage"]="0:0:755"
    ["/usr/local/bin/molt"]="0:0:755"
    ["/usr/local/bin/wingspan"]="0:0:755"
    ["/usr/local/bin/roost"]="0:0:755"
    ["/usr/local/bin/roost-wizard"]="0:0:755"
    ["/usr/local/bin/chirp"]="0:0:755"
)
