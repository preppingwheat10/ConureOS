// Copyright (c) 2026 Aditya Ghosh and ConureOS Contributors
// SPDX-License-Identifier: GPL-3.0-only
//

use slint::SharedString;
use std::env;
use std::path::Path;
use std::io::Write;
use std::process::{Command, Output, Stdio};

slint::slint! {
    #[edition = "1.19"]
    import { ScrollView } from "std-widgets.slint";

    component ToggleChoice inherits Rectangle {
        in property <string> label;
        in-out property <bool> checked: false;
        height: 34px;
        background: rgb(11, 14, 20);
        border-width: 1px;
        border-color: #1f2735;
        HorizontalLayout {
            padding-left: 10px;
            spacing: 10px;
            Rectangle {
                width: 16px;
                height: 16px;
                border-width: 1px;
                border-color: root.checked ? #F5C400 : #1f2735;
                background: root.checked ? #F5C400 : rgb(11, 14, 20);
                Text { text: root.checked ? "✓" : ""; color: rgb(11, 14, 20); font-family: "JetBrains Mono"; font-size: 12px; horizontal-alignment: center; vertical-alignment: center; }
            }
            Text { text: root.label; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 13px; vertical-alignment: center; }
            TouchArea { horizontal-stretch: 1; vertical-stretch: 1; clicked => { root.checked = !root.checked; } }
        }
    }

    component FlatpakChoice inherits Rectangle {
        in property <string> label;
        in-out property <bool> checked: false;
        callback changed(bool);
        height: 34px;
        background: rgb(11, 14, 20);
        border-width: 1px;
        border-color: #1f2735;
        HorizontalLayout {
            padding-left: 10px;
            spacing: 10px;
            Rectangle {
                width: 16px;
                height: 16px;
                border-width: 1px;
                border-color: root.checked ? #F5C400 : #1f2735;
                background: root.checked ? #F5C400 : rgb(11, 14, 20);
                Text { text: root.checked ? "✓" : ""; color: rgb(11, 14, 20); font-family: "JetBrains Mono"; font-size: 12px; horizontal-alignment: center; vertical-alignment: center; }
            }
            Text { text: root.label; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 13px; vertical-alignment: center; }
            TouchArea {
                horizontal-stretch: 1;
                vertical-stretch: 1;
                clicked => { root.checked = !root.checked; root.changed(root.checked); }
            }
        }
    }

    component ActionButton inherits Rectangle {
        in property <string> label;
        in property <bool> primary: false;
        in property <bool> action-enabled: true;
        callback clicked();
        height: 38px;
        min-width: 112px;
        background: root.primary ? #F5C400 : rgb(11, 14, 20);
        border-width: 1px;
        border-color: root.primary ? #F5C400 : #1f2735;
        Text {
            text: root.label;
            color: root.primary ? rgb(11, 14, 20) : #e6edf3;
            font-family: "JetBrains Mono";
            font-size: 13px;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
        TouchArea {
            x: 0px;
            y: 0px;
            width: parent.width;
            height: parent.height;
            enabled: root.action-enabled;
            clicked => { root.clicked(); }
        }
    }

    component NavButton inherits Rectangle {
        in property <string> label;
        in property <int> page;
        in property <int> selected;
        callback clicked(int);
        height: 40px;
        background: root.page == root.selected ? #1f2735 : rgb(11, 14, 20);
        border-width: root.page == root.selected ? 1px : 0px;
        border-color: #F5C400;
        Text { text: root.label; color: root.page == root.selected ? #F5C400 : #e6edf3; font-family: "JetBrains Mono"; font-size: 13px; vertical-alignment: center; horizontal-alignment: left; x: 12px; }
        TouchArea { x: 0px; y: 0px; width: parent.width; height: parent.height; clicked => { root.clicked(root.page); } }
    }

    export component RoostGui inherits Window {
        title: "Roost — ConureOS";
        width: 900px;
        height: 660px;
        background: rgb(11, 14, 20);

        in-out property <int> page: 0;
        in-out property <string> status: "Ready. Actions run only after you select them.";
        in-out property <string> report: "Select Run Diagnostics to generate a local, dry-run chirp report.";
        in-out property <bool> updates_opt_in: false;
        in-out property <bool> browser_selected: false;
        in-out property <bool> vlc_selected: false;
        in-out property <bool> steam_selected: false;
        in-out property <bool> bottles_opt_in: false;
        in-out property <bool> waydroid_opt_in: false;

        callback install_updates();
        callback restart_guidance();
        callback install_flatpaks(bool, bool, bool);
        callback launch_bottles();
        callback launch_waydroid();
        callback run_diagnostics();
        callback copy_report();

        VerticalLayout {
            padding: 18px;
            spacing: 12px;
            HorizontalLayout {
                spacing: 14px;
                Rectangle { width: 150px; height: 48px; background: #F5C400; Text { text: "ROOST"; color: rgb(11, 14, 20); font-family: "JetBrains Mono"; font-size: 22px; font-weight: 700; horizontal-alignment: center; vertical-alignment: center; } }
                VerticalLayout {
                    spacing: 2px;
                    Text { text: "ConureOS control center"; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 18px; }
                    Text { text: "On-demand desktop tools · no background service"; color: #F5C400; font-family: "JetBrains Mono"; font-size: 12px; }
                }
                Rectangle { horizontal-stretch: 1; }
                ActionButton { label: "Close"; clicked => { root.hide(); } }
            }
            Rectangle { height: 1px; background: #1f2735; }
            HorizontalLayout {
                spacing: 14px;
                VerticalLayout {
                    width: 185px;
                    spacing: 6px;
                    NavButton { label: "Updates"; page: 0; selected: root.page; clicked(p) => { root.page = p; } }
                    NavButton { label: "Essentials & Runtimes"; page: 1; selected: root.page; clicked(p) => { root.page = p; } }
                    NavButton { label: "Diagnostics (chirp)"; page: 2; selected: root.page; clicked(p) => { root.page = p; } }
                    NavButton { label: "About ConureOS"; page: 3; selected: root.page; clicked(p) => { root.page = p; } }
                }
                Rectangle { width: 1px; background: #1f2735; }
                VerticalLayout {
                    spacing: 12px;
                    if (root.page == 0): VerticalLayout {
                        spacing: 12px;
                        Text { text: "Updates"; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 20px; }
                        Rectangle { height: 78px; background: #1f2735; border-width: 1px; border-color: #F5C400; VerticalLayout { padding: 10px; spacing: 4px; Text { text: "Update Available"; color: #F5C400; font-family: "JetBrains Mono"; font-size: 16px; font-weight: 700; } Text { text: "Review and install system packages when you choose."; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 12px; } } }
                        Rectangle { height: 78px; background: #1f2735; border-width: 1px; border-color: #F5C400; VerticalLayout { padding: 10px; spacing: 4px; Text { text: "Security Update Available"; color: #F5C400; font-family: "JetBrains Mono"; font-size: 16px; font-weight: 700; } Text { text: "Security updates use the same explicit install action."; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 12px; } } }
                        ToggleChoice { label: "Opt in to update installation"; checked <=> root.updates_opt_in; }
                        HorizontalLayout { spacing: 10px; ActionButton { label: "Install"; primary: true; action-enabled: root.updates_opt_in; clicked => { root.install_updates(); } } ActionButton { label: "Restart to finish"; action-enabled: root.updates_opt_in; clicked => { root.restart_guidance(); } } }
                        Text { text: "Restart is always manual. Install first previews roost health and featherback's snapshot guard."; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 12px; wrap: word-wrap; }
                    }
                    if (root.page == 1): VerticalLayout {
                        spacing: 10px;
                        Text { text: "Essentials & Runtimes"; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 20px; }
                        Text { text: "Selected Flatpaks install into ConureNest at /mnt/nest/apps/flatpak."; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 12px; wrap: word-wrap; }
                        FlatpakChoice { label: "Firefox · org.mozilla.firefox"; checked <=> root.browser_selected; }
                        FlatpakChoice { label: "VLC · org.videolan.VLC"; checked <=> root.vlc_selected; }
                        FlatpakChoice { label: "Steam · com.valvesoftware.Steam"; checked <=> root.steam_selected; }
                        ActionButton { label: "Install selected Flatpaks"; primary: true; clicked => { root.install_flatpaks(root.browser_selected, root.vlc_selected, root.steam_selected); } }
                        Rectangle { height: 1px; background: #1f2735; }
                        Text { text: "Optional compatibility runtimes"; color: #F5C400; font-family: "JetBrains Mono"; font-size: 15px; }
                        ToggleChoice { label: "Allow cage mediated runtime launch"; checked <=> root.bottles_opt_in; }
                        HorizontalLayout { spacing: 10px; ActionButton { label: "Launch Bottles"; action-enabled: root.bottles_opt_in; clicked => { root.launch_bottles(); } } }
                        ToggleChoice { label: "Allow Waydroid launch"; checked <=> root.waydroid_opt_in; }
                        HorizontalLayout { spacing: 10px; ActionButton { label: "Launch Waydroid"; action-enabled: root.waydroid_opt_in; clicked => { root.launch_waydroid(); } } }
                    }
                    if (root.page == 2): VerticalLayout {
                        spacing: 10px;
                        Text { text: "Diagnostics (chirp)"; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 20px; }
                        Text { text: "Runs chirp autopsy in dry-run mode. No journal data leaves this machine."; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 12px; wrap: word-wrap; }
                        ActionButton { label: "Run Diagnostics"; primary: true; clicked => { root.run_diagnostics(); } }
                        Rectangle {
                            vertical-stretch: 1;
                            background: rgb(11, 14, 20);
                            border-width: 1px;
                            border-color: #1f2735;
                            ScrollView {
                                x: 1px; y: 1px;
                                width: parent.width - 2px;
                                height: parent.height - 2px;
                                content-width: self.width;
                                content-height: 620px;
                                vertical-scrollbar-policy: always-off;
                                horizontal-scrollbar-policy: always-off;
                                Rectangle {
                                    width: parent.width;
                                    height: 620px;
                                    background: rgb(11, 14, 20);
                                    Text { x: 10px; y: 10px; width: parent.width - 20px; height: parent.height - 20px; text: root.report; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 12px; wrap: word-wrap; }
                                }
                            }
                        }
                        HorizontalLayout { spacing: 10px; ActionButton { label: "Copy Report"; primary: true; clicked => { root.copy_report(); } } Text { text: "Copies the local report to the Wayland clipboard."; color: #F5C400; font-family: "JetBrains Mono"; font-size: 11px; vertical-alignment: center; } }
                    }
                    if (root.page == 3): VerticalLayout {
                        spacing: 12px;
                        Text { text: "About ConureOS"; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 20px; }
                        Text { text: "ConureOS v0.1 · Plume"; color: #F5C400; font-family: "JetBrains Mono"; font-size: 16px; }
                        Text { text: "License: GPL-3.0-only. Source may be used and redistributed under the terms in LICENSE."; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 13px; wrap: word-wrap; }
                        Text { text: "Branding: ConureOS names, logos, and product marks are governed separately by TRADEMARKS.md; the GPL license does not grant trademark rights."; color: #e6edf3; font-family: "JetBrains Mono"; font-size: 13px; wrap: word-wrap; }
                        Text { text: "Creator: Aditya Ghosh"; color: #F5C400; font-family: "JetBrains Mono"; font-size: 14px; }
                    }
                    Rectangle { height: 1px; background: #1f2735; }
                    Text { text: root.status; color: #F5C400; font-family: "JetBrains Mono"; font-size: 12px; wrap: word-wrap; }
                }
            }
        }
    }
}

fn command_output(program: &str, args: &[&str]) -> Result<Output, String> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("Could not start {program}: {error}"))
}

fn output_text(output: &Output) -> String {
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    if text.len() > 24_000 {
        text.truncate(24_000);
        text.push_str("\n[output clipped]");
    }
    text
}

fn run_text(program: &str, args: &[&str]) -> Result<String, String> {
    let output = command_output(program, args)?;
    let text = output_text(&output);
    if output.status.success() {
        Ok(text)
    } else {
        Err(format!("{program} exited with {}\n{text}", output.status))
    }
}

fn status_message(ui: &RoostGui, message: impl Into<SharedString>) {
    ui.set_status(message.into());
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = RoostGui::new()?;

    let install_ui = ui.as_weak();
    ui.on_install_updates(move || {
        let Some(ui) = install_ui.upgrade() else { return };
        match run_text("roost", &["health"]) {
            Err(error) => status_message(&ui, format!("Update stopped: roost health check failed. {error}")),
            Ok(health) => match run_text("featherback", &["pre-upgrade", "--dry-run"]) {
                Err(error) => status_message(&ui, format!("Update stopped: snapshot guard preview failed. {error}")),
                Ok(preview) => {
                    match run_text("roost", &["launch", "pkexec", "pacman", "-Syu", "--noconfirm"]) {
                        Ok(result) => status_message(&ui, format!("Install finished. Restart manually if requested.\n{}\n{}\n{}", health.trim(), preview.trim(), result.trim())),
                        Err(error) => status_message(&ui, format!("Install did not complete. Restart was not requested.\n{}\n{}\n{}", health.trim(), preview.trim(), error)),
                    }
                }
            },
        }
    });

    let restart_ui = ui.as_weak();
    ui.on_restart_guidance(move || {
        let Some(ui) = restart_ui.upgrade() else { return };
        let preview = run_text("featherback", &["post-upgrade", "--dry-run"])
            .unwrap_or_else(|error| format!("featherback preview unavailable: {error}"));
        status_message(&ui, format!("Restart is manual. Save your work, then use your desktop's Restart action when ready.\n{preview}"));
    });

    let flatpak_ui = ui.as_weak();
    ui.on_install_flatpaks(move |browser, vlc, steam| {
        let Some(ui) = flatpak_ui.upgrade() else { return };
        let nest = env::var("CONURE_NEST_DIR").unwrap_or_else(|_| "/mnt/nest".to_string());
        let flatpak_dir = Path::new(&nest).join("apps/flatpak");
        let mounted = Command::new("mountpoint")
            .args(["-q", "--", nest.as_str()])
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        if !mounted {
            status_message(&ui, format!("ConureNest is not mounted at {nest}. Mount it before installing Flatpaks."));
            return;
        }
        if !flatpak_dir.is_dir() {
            status_message(&ui, format!("ConureNest Flatpak directory is unavailable: {}. Mount ConureNest before installing.", flatpak_dir.display()));
            return;
        }
        let mut ids = Vec::new();
        if browser { ids.push("org.mozilla.firefox"); }
        if vlc { ids.push("org.videolan.VLC"); }
        if steam { ids.push("com.valvesoftware.Steam"); }
        if ids.is_empty() {
            status_message(&ui, "Select at least one Flatpak first.");
            return;
        }
        let mut command = Command::new("flatpak");
        command.args(["install", "--user", "--assumeyes", "flathub"]);
        command.args(ids.iter().copied());
        command.env("FLATPAK_USER_DIR", &flatpak_dir);
        let message = command.output().map(|out| {
            let text = output_text(&out);
            if out.status.success() { format!("Flatpak install finished in {}.\n{text}", flatpak_dir.display()) }
            else { format!("Flatpak install failed.\n{text}") }
        }).unwrap_or_else(|error| format!("Could not start flatpak: {error}"));
        status_message(&ui, message);
    });

    let bottles_ui = ui.as_weak();
    ui.on_launch_bottles(move || {
        let Some(ui) = bottles_ui.upgrade() else { return };
        match Command::new("cage").args(["payload", "/usr/bin/flatpak", "run", "--user", "com.usebottles.bottles"]).spawn() {
            Ok(_) => status_message(&ui, "Bottles launch requested through cage."),
            Err(error) => status_message(&ui, format!("Could not launch Bottles through cage: {error}")),
        }
    });

    let waydroid_ui = ui.as_weak();
    ui.on_launch_waydroid(move || {
        let Some(ui) = waydroid_ui.upgrade() else { return };
        match Command::new("cage").args(["waydroid", "show-full-ui"]).spawn() {
            Ok(_) => status_message(&ui, "Waydroid launch requested through cage."),
            Err(error) => status_message(&ui, format!("Could not launch Waydroid through cage: {error}")),
        }
    });

    let diagnostics_ui = ui.as_weak();
    ui.on_run_diagnostics(move || {
        let Some(ui) = diagnostics_ui.upgrade() else { return };
        let mut command = Command::new("chirp");
        command.args(["autopsy", "conure-nest.service", "--dry-run"]);
        command.env_remove("CHIRP_API_URL").env_remove("CHIRP_API_KEY");
        let report = match command.output() {
            Ok(output) => output_text(&output),
            Err(error) => format!("chirp unavailable ({error}).\nLocal fallback: diagnostics were not run. No journal data was collected or transmitted."),
        };
        ui.set_report(report.clone().into());
        status_message(&ui, "Local dry-run report ready. Use Copy Report to copy it.");
    });

    let copy_ui = ui.as_weak();
    ui.on_copy_report(move || {
        let Some(ui) = copy_ui.upgrade() else { return };
        let report = ui.get_report().to_string();
        let result = (|| -> Result<(), String> {
            let mut child = Command::new("wl-copy")
                .arg("--paste-once")
                .stdin(Stdio::piped())
                .spawn()
                .map_err(|error| format!("Could not start wl-copy: {error}"))?;
            let mut stdin = child.stdin.take().ok_or_else(|| "wl-copy stdin unavailable".to_string())?;
            stdin.write_all(report.as_bytes()).map_err(|error| format!("Could not send report to wl-copy: {error}"))?;
            drop(stdin);
            Ok(())
        })();
        status_message(&ui, result.map(|_| "Report copied to the Wayland clipboard.".to_string()).unwrap_or_else(|error| error));
    });

    ui.run()
}
