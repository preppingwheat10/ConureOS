use conure_hal::storage::{is_path_mounted, nest_dir_from_env, nest_state_path_from_env, NestState};
use conure_hal::time::now_rfc3339;
use conure_hal::NEST_LABEL;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const NEST_SUBDIRS: &[&str] = &[
    "apps/flatpak",
    "apps/payloads",
    "canopy/bottles",
    "canopy/waydroid",
    "canopy/darling",
    "config",
    "home",
    "molt-meta/info",
    "molt-meta/files",
    "projects",
];

fn print_usage() {
    eprintln!(
        "Usage: nestkeeper <mount|init|verify|status> [--nest-dir <path>] [--state <path>] [--verify-ringband]"
    );
}

fn ensure_layout(nest_dir: &Path) -> std::io::Result<()> {
    for rel in NEST_SUBDIRS {
        fs::create_dir_all(nest_dir.join(rel))?;
    }
    let fp_list = nest_dir.join("apps/flatpak.list");
    if !fp_list.exists() {
        fs::write(fp_list, "")?;
    }
    let state_json = nest_dir.join("apps/state.json");
    if !state_json.exists() {
        let initial = format!(
            "{{\n  \"schema\": 1,\n  \"updated_at\": \"{}\",\n  \"payloads\": [],\n  \"flatpaks\": []\n}}\n",
            now_rfc3339()
        );
        fs::write(state_json, initial)?;
    }
    Ok(())
}

fn find_label_device(label: &str) -> Option<String> {
    let output = Command::new("blkid")
        .args(["-L", label])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let dev = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if dev.is_empty() {
        None
    } else {
        Some(dev)
    }
}

fn device_uuid(source: &str) -> String {
    if !source.starts_with("/dev/") {
        return "directory-local".to_string();
    }
    let output = Command::new("blkid")
        .args(["-s", "UUID", "-o", "value", source])
        .output();
    match output {
        Ok(out) if out.status.success() => {
            let uuid = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if uuid.is_empty() {
                "unknown".to_string()
            } else {
                uuid
            }
        }
        _ => "unknown".to_string(),
    }
}

fn verify_ringband(nest_dir: &Path, current_uuid: &str) -> Result<bool, String> {
    let pin_path = nest_dir.join("config/ringband.uuid");
    if !pin_path.exists() {
        return Ok(true);
    }
    if let Ok(status) = Command::new("unleash")
        .args(["is-enabled", "ringband"])
        .status()
    {
        if !status.success() {
            return Ok(true);
        }
    }
    let pinned = fs::read_to_string(&pin_path)
        .map_err(|e| format!("failed reading {}: {}", pin_path.display(), e))?;
    let pinned = pinned.trim();
    if pinned == current_uuid {
        Ok(true)
    } else {
        Err(format!(
            "ringband UUID mismatch: pinned='{}' actual='{}'",
            pinned, current_uuid
        ))
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut cmd = "status".to_string();
    let mut nest_dir = nest_dir_from_env();
    let mut state_path = nest_state_path_from_env();
    let mut check_ringband = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "mount" | "init" | "verify" | "status" => {
                cmd = args[i].clone();
                i += 1;
            }
            "--nest-dir" => {
                if i + 1 >= args.len() {
                    eprintln!("ERROR: --nest-dir requires a path");
                    return ExitCode::from(1);
                }
                nest_dir = args[i + 1].clone();
                i += 2;
            }
            "--state" => {
                if i + 1 >= args.len() {
                    eprintln!("ERROR: --state requires a path");
                    return ExitCode::from(1);
                }
                state_path = args[i + 1].clone();
                i += 2;
            }
            "--verify-ringband" => {
                check_ringband = true;
                i += 1;
            }
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("ERROR: unknown argument '{}'", other);
                print_usage();
                return ExitCode::from(1);
            }
        }
    }

    let nest_path = PathBuf::from(&nest_dir);
    let state_file = PathBuf::from(&state_path);

    match cmd.as_str() {
        "init" => {
            if let Err(e) = ensure_layout(&nest_path) {
                eprintln!("ERROR: failed initializing {}: {}", nest_path.display(), e);
                return ExitCode::from(1);
            }
            println!("nestkeeper: initialized layout at {}", nest_path.display());
            ExitCode::SUCCESS
        }
        "mount" => {
            if let Err(e) = fs::create_dir_all(&nest_path) {
                eprintln!("ERROR: cannot create {}: {}", nest_path.display(), e);
                return ExitCode::from(1);
            }
            let mut source = "directory-local".to_string();
            let mut mounted = is_path_mounted(&nest_path);

            if !mounted {
                if let Some(dev) = find_label_device(NEST_LABEL) {
                    let status = Command::new("mount")
                        .args([dev.as_str(), nest_dir.as_str()])
                        .status();
                    if let Ok(st) = status {
                        if st.success() {
                            mounted = true;
                            source = dev;
                        }
                    }
                }
            } else if let Some(dev) = find_label_device(NEST_LABEL) {
                source = dev;
            }

            if let Err(e) = ensure_layout(&nest_path) {
                eprintln!("ERROR: failed ensuring ConureNest layout: {}", e);
                return ExitCode::from(1);
            }

            let uuid = device_uuid(&source);
            let ringband_ok = if check_ringband {
                match verify_ringband(&nest_path, &uuid) {
                    Ok(ok) => ok,
                    Err(err) => {
                        eprintln!("ERROR: {}", err);
                        return ExitCode::from(3);
                    }
                }
            } else {
                true
            };

            let state = NestState {
                mounted: mounted || nest_path.join("apps").is_dir(),
                mount_path: nest_dir,
                source,
                uuid,
                ringband_verified: ringband_ok,
                updated_at: now_rfc3339(),
            };
            if let Err(e) = state.write_atomic(&state_file) {
                eprintln!("WARN: failed writing {}: {}", state_file.display(), e);
            } else {
                println!(
                    "nestkeeper: ConureNest ready at {} (state -> {})",
                    state.mount_path,
                    state_file.display()
                );
            }
            ExitCode::SUCCESS
        }
        "verify" => {
            let source = find_label_device(NEST_LABEL).unwrap_or_else(|| "directory-local".into());
            let uuid = device_uuid(&source);
            match verify_ringband(&nest_path, &uuid) {
                Ok(_) => {
                    println!("nestkeeper: ConureNest verified (uuid={})", uuid);
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("ERROR: {}", err);
                    ExitCode::from(3)
                }
            }
        }
        "status" => {
            let state_raw = fs::read_to_string(&state_file);
            if let Ok(raw) = state_raw {
                print!("{}", raw);
                ExitCode::SUCCESS
            } else {
                let present = nest_path.join("apps").is_dir();
                let source =
                    find_label_device(NEST_LABEL).unwrap_or_else(|| "directory-local".into());
                let state = NestState {
                    mounted: present,
                    mount_path: nest_dir,
                    source: source.clone(),
                    uuid: device_uuid(&source),
                    ringband_verified: false,
                    updated_at: now_rfc3339(),
                };
                print!("{}", state.to_json());
                ExitCode::SUCCESS
            }
        }
        _ => ExitCode::from(1),
    }
}
