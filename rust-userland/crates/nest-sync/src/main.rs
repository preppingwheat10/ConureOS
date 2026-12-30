use conure_hal::storage::nest_dir_from_env;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Debug, Clone)]
struct NestManifest {
    flatpaks: Vec<String>,
    waydroid: bool,
    wine: bool,
    darling: bool,
    perchguard_ports: Vec<String>,
    unleash_overrides: Vec<String>,
    sway_scale: String,
}

impl Default for NestManifest {
    fn default() -> Self {
        Self {
            flatpaks: Vec::new(),
            waydroid: false,
            wine: false,
            darling: false,
            perchguard_ports: Vec::new(),
            unleash_overrides: Vec::new(),
            sway_scale: "1".to_string(),
        }
    }
}

impl NestManifest {
    fn to_toml(&self) -> String {
        let fmt_list = |items: &[String]| -> String {
            let quoted: Vec<String> = items
                .iter()
                .map(|s| format!("\"{}\"", s.replace('"', "\\\"")))
                .collect();
            format!("[{}]", quoted.join(", "))
        };
        format!(
            "# ConureOS declarative workspace manifest (managed by nest-sync)\n\
             flatpaks = {}\n\
             canopy = {{ waydroid = {}, wine = {}, darling = {} }}\n\
             perchguard_ports = {}\n\
             unleash_overrides = {}\n\
             sway_scale = \"{}\"\n",
            fmt_list(&self.flatpaks),
            self.waydroid,
            self.wine,
            self.darling,
            fmt_list(&self.perchguard_ports),
            fmt_list(&self.unleash_overrides),
            self.sway_scale.replace('"', "")
        )
    }

    fn parse(raw: &str) -> Self {
        let mut m = Self::default();
        for line in raw.lines() {
            let trimmed = line.split('#').next().unwrap_or("").trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix("flatpaks") {
                if let Some((_, v)) = rest.split_once('=') {
                    m.flatpaks = parse_string_list(v);
                }
            } else if let Some(rest) = trimmed.strip_prefix("perchguard_ports") {
                if let Some((_, v)) = rest.split_once('=') {
                    m.perchguard_ports = parse_string_list(v);
                }
            } else if let Some(rest) = trimmed.strip_prefix("unleash_overrides") {
                if let Some((_, v)) = rest.split_once('=') {
                    m.unleash_overrides = parse_string_list(v);
                }
            } else if let Some(rest) = trimmed.strip_prefix("sway_scale") {
                if let Some((_, v)) = rest.split_once('=') {
                    m.sway_scale = v.trim().trim_matches('"').to_string();
                }
            } else if let Some(rest) = trimmed.strip_prefix("canopy") {
                if let Some((_, v)) = rest.split_once('=') {
                    m.waydroid = parse_inline_bool(v, "waydroid");
                    m.wine = parse_inline_bool(v, "wine");
                    m.darling = parse_inline_bool(v, "darling");
                }
            }
        }
        m
    }
}

fn parse_string_list(val: &str) -> Vec<String> {
    let inner = val.trim().trim_start_matches('[').trim_end_matches(']');
    inner
        .split(',')
        .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn parse_inline_bool(val: &str, key: &str) -> bool {
    let inner = val.trim().trim_start_matches('{').trim_end_matches('}');
    for pair in inner.split(',') {
        if let Some((k, v)) = pair.split_once('=') {
            if k.trim() == key {
                return v.trim() == "true";
            }
        }
    }
    false
}

fn snapshot_current(nest_dir: &Path) -> NestManifest {
    let mut m = NestManifest::default();

    // 1. Installed Flatpaks
    let fp_list = nest_dir.join("apps/flatpak.list");
    if let Ok(raw) = fs::read_to_string(fp_list) {
        m.flatpaks = raw
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        m.flatpaks.sort();
        m.flatpaks.dedup();
    }

    // 2. Canopy directory toggles
    m.waydroid = nest_dir.join("canopy/waydroid/images").is_dir()
        || nest_dir.join("canopy/waydroid/data").is_dir();
    m.wine = fs::read_dir(nest_dir.join("canopy/bottles"))
        .map(|mut rd| rd.next().is_some())
        .unwrap_or(false);
    m.darling = nest_dir.join("canopy/darling/prefix").is_dir();

    // 3. Active perch-leash / perchguard dev ports
    if let Ok(rd) = fs::read_dir("/run/conure-perch-leash") {
        for ent in rd.flatten() {
            if let Some(name) = ent.file_name().to_str() {
                if let Some(port) = name.strip_suffix(".port") {
                    m.perchguard_ports.push(port.to_string());
                }
            }
        }
        m.perchguard_ports.sort();
    }

    // 4. unleash overrides
    if let Ok(raw) = fs::read_to_string("/etc/conureos/unleash.state") {
        for line in raw.lines() {
            if let Some((k, v)) = line.split_once('=') {
                if v.trim().starts_with("off") {
                    m.unleash_overrides.push(k.trim().to_string());
                }
            }
        }
        m.unleash_overrides.sort();
    }

    // 5. Sway display scale
    if let Ok(home) = env::var("HOME") {
        let sway_user = PathBuf::from(home).join(".config/sway/conure-user.conf");
        if let Ok(raw) = fs::read_to_string(sway_user) {
            for line in raw.lines() {
                if let Some(rest) = line.trim().strip_prefix("output * scale ") {
                    m.sway_scale = rest.trim().to_string();
                    break;
                }
            }
        }
    }
    m
}

fn print_usage() {
    eprintln!("Usage: nest-sync <export|apply|status> [--manifest <path>] [--dry-run]");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let nest_dir = PathBuf::from(nest_dir_from_env());
    let mut manifest_path = nest_dir.join("config/nest.toml");
    let mut cmd = "status".to_string();
    let mut dry_run = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "export" | "apply" | "status" => {
                cmd = args[i].clone();
                i += 1;
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
            }
            "--manifest" => {
                if i + 1 >= args.len() {
                    eprintln!("ERROR: --manifest requires a path");
                    return ExitCode::from(1);
                }
                manifest_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("ERROR: unknown argument '{other}'");
                print_usage();
                return ExitCode::from(1);
            }
        }
    }

    match cmd.as_str() {
        "export" => {
            let snap = snapshot_current(&nest_dir);
            let body = snap.to_toml();
            if dry_run {
                println!("[dry-run] Would write {}:\n{}", manifest_path.display(), body);
                return ExitCode::SUCCESS;
            }
            if let Some(parent) = manifest_path.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    eprintln!("ERROR: cannot create {}: {e}", parent.display());
                    return ExitCode::from(1);
                }
            }
            let tmp = manifest_path.with_extension("toml.tmp");
            if let Err(e) = fs::write(&tmp, &body).and_then(|_| fs::rename(&tmp, &manifest_path)) {
                eprintln!("ERROR: failed writing {}: {e}", manifest_path.display());
                return ExitCode::from(1);
            }
            println!("nest-sync: exported state -> {}", manifest_path.display());
            ExitCode::SUCCESS
        }
        "apply" => {
            let current = snapshot_current(&nest_dir);
            let desired = match fs::read_to_string(&manifest_path) {
                Ok(raw) => NestManifest::parse(&raw),
                Err(_) if dry_run => {
                    println!(
                        "[dry-run] {} not found; previewing default diff (0 actions)",
                        manifest_path.display()
                    );
                    return ExitCode::SUCCESS;
                }
                Err(e) => {
                    eprintln!(
                        "ERROR: cannot read manifest {}: {e}",
                        manifest_path.display()
                    );
                    return ExitCode::from(1);
                }
            };

            let mut actions = 0usize;
            for fp in &desired.flatpaks {
                if !current.flatpaks.contains(fp) {
                    actions += 1;
                    if dry_run {
                        println!("[dry-run] flatpak install --user -y flathub {fp}");
                    } else {
                        let _ = Command::new("flatpak")
                            .env("FLATPAK_USER_DIR", nest_dir.join("apps/flatpak"))
                            .args(["install", "--user", "-y", "flathub", fp])
                            .status();
                    }
                }
            }
            if desired.waydroid && !current.waydroid {
                actions += 1;
                if dry_run {
                    println!("[dry-run] beak-sync waydroid init");
                } else {
                    let _ = Command::new("beak-sync").args(["waydroid", "init"]).status();
                }
            }
            if desired.wine && !current.wine {
                actions += 1;
                if dry_run {
                    println!("[dry-run] beak-sync bottle init default");
                } else {
                    let _ = Command::new("beak-sync")
                        .args(["bottle", "init", "default"])
                        .status();
                }
            }
            if desired.darling && !current.darling {
                actions += 1;
                if dry_run {
                    println!("[dry-run] beak-sync darling init");
                } else {
                    let _ = Command::new("beak-sync").args(["darling", "init"]).status();
                }
            }
            for port_spec in &desired.perchguard_ports {
                if !current.perchguard_ports.contains(port_spec) {
                    actions += 1;
                    let port_num = port_spec.split('/').next().unwrap_or(port_spec);
                    if dry_run {
                        println!("[dry-run] perch-leash dev-open {port_num} --for 2h");
                    } else {
                        let _ = Command::new("perch-leash")
                            .args(["dev-open", port_num, "--for", "2h"])
                            .status();
                    }
                }
            }
            if desired.sway_scale != current.sway_scale {
                actions += 1;
                if dry_run {
                    println!(
                        "[dry-run] update ~/.config/sway/conure-user.conf scale={}",
                        desired.sway_scale
                    );
                } else if let Ok(home) = env::var("HOME") {
                    let path = PathBuf::from(home).join(".config/sway/conure-user.conf");
                    if let Some(parent) = path.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::write(
                        &path,
                        format!(
                            "# Managed by nest-sync\noutput * scale {}\n",
                            desired.sway_scale
                        ),
                    );
                }
            }
            for ov in &desired.unleash_overrides {
                if !current.unleash_overrides.contains(ov) {
                    actions += 1;
                    println!(
                        "INFO: manifest requests unleash override '{ov}' — apply manually with: sudo unleash off {ov}"
                    );
                }
            }
            println!(
                "nest-sync: {} {} change(s) from {}",
                if dry_run { "planned" } else { "applied" },
                actions,
                manifest_path.display()
            );
            ExitCode::SUCCESS
        }
        "status" => {
            let exists = manifest_path.exists();
            println!(
                "nest-sync: manifest={} ({})",
                manifest_path.display(),
                if exists { "present" } else { "not exported yet" }
            );
            if exists {
                if let Ok(raw) = fs::read_to_string(&manifest_path) {
                    print!("{raw}");
                }
            }
            ExitCode::SUCCESS
        }
        _ => ExitCode::from(1),
    }
}
