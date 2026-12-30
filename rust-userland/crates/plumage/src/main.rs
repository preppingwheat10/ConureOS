use conure_hal::json::{escape, string_array};
use conure_hal::storage::nest_dir_from_env;
use conure_hal::time::now_rfc3339;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn print_usage() {
    eprintln!(
        "Usage: plumage <scan|list|install-payload <file>|remove-payload <name>|export-list> [--nest-dir <path>]"
    );
}

fn scan_payloads(payloads_dir: &Path) -> Vec<String> {
    let mut items = Vec::new();
    let entries = match fs::read_dir(payloads_dir) {
        Ok(e) => e,
        Err(_) => return items,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                items.push(name.to_string());
            }
        }
    }
    items.sort();
    items
}

fn scan_flatpaks(nest_dir: &Path) -> Vec<String> {
    let fp_dir = nest_dir.join("apps/flatpak");
    if let Ok(out) = Command::new("flatpak")
        .env("FLATPAK_USER_DIR", &fp_dir)
        .args(["list", "--user", "--app", "--columns=application"])
        .output()
    {
        if out.status.success() {
            let mut apps: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            apps.sort();
            apps.dedup();
            return apps;
        }
    }

    let list_file = nest_dir.join("apps/flatpak.list");
    if let Ok(raw) = fs::read_to_string(list_file) {
        let mut apps: Vec<String> = raw
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        apps.sort();
        apps.dedup();
        return apps;
    }
    Vec::new()
}

fn write_state(nest_dir: &Path, payloads: &[String], flatpaks: &[String]) -> std::io::Result<()> {
    let apps_dir = nest_dir.join("apps");
    fs::create_dir_all(&apps_dir)?;
    let list_path = apps_dir.join("flatpak.list");
    fs::write(
        &list_path,
        if flatpaks.is_empty() {
            String::new()
        } else {
            format!("{}\n", flatpaks.join("\n"))
        },
    )?;

    let state_json = format!(
        "{{\n  \"schema\": 1,\n  \"updated_at\": \"{}\",\n  \"nest_dir\": \"{}\",\n  \"payloads\": {},\n  \"flatpaks\": {}\n}}\n",
        now_rfc3339(),
        escape(&nest_dir.to_string_lossy()),
        string_array(payloads),
        string_array(flatpaks)
    );
    let tmp = apps_dir.join("state.json.tmp");
    let final_path = apps_dir.join("state.json");
    fs::write(&tmp, state_json)?;
    fs::rename(&tmp, &final_path)?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return ExitCode::from(1);
    }

    let mut nest_dir = nest_dir_from_env();
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--nest-dir" => {
                if i + 1 >= args.len() {
                    eprintln!("ERROR: --nest-dir requires a path");
                    return ExitCode::from(1);
                }
                nest_dir = args[i + 1].clone();
                i += 2;
            }
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                positional.push(other.to_string());
                i += 1;
            }
        }
    }

    let nest_path = PathBuf::from(&nest_dir);
    let payloads_dir = nest_path.join("apps/payloads");
    let cmd = positional.first().map(|s| s.as_str()).unwrap_or("list");

    match cmd {
        "scan" | "export-list" => {
            let payloads = scan_payloads(&payloads_dir);
            let flatpaks = scan_flatpaks(&nest_path);
            if let Err(e) = write_state(&nest_path, &payloads, &flatpaks) {
                eprintln!("ERROR: failed writing state.json: {}", e);
                return ExitCode::from(1);
            }
            println!(
                "plumage: {} payload(s), {} flatpak(s) -> {}/apps/state.json",
                payloads.len(),
                flatpaks.len(),
                nest_dir
            );
            ExitCode::SUCCESS
        }
        "list" => {
            let payloads = scan_payloads(&payloads_dir);
            let flatpaks = scan_flatpaks(&nest_path);
            println!("=== ConureOS Applications (plumage) ===");
            println!("Payloads ({}):", payloads.len());
            for p in &payloads {
                println!("  - {}", p);
            }
            println!("Flatpaks ({}):", flatpaks.len());
            for f in &flatpaks {
                println!("  - {}", f);
            }
            ExitCode::SUCCESS
        }
        "install-payload" => {
            let src = match positional.get(1) {
                Some(s) => PathBuf::from(s),
                None => {
                    eprintln!("ERROR: install-payload requires a source file path");
                    return ExitCode::from(1);
                }
            };
            if !src.is_file() {
                eprintln!("ERROR: source file not found: {}", src.display());
                return ExitCode::from(1);
            }
            let name = match src.file_name() {
                Some(n) => n,
                None => {
                    eprintln!("ERROR: invalid filename");
                    return ExitCode::from(1);
                }
            };
            if let Err(e) = fs::create_dir_all(&payloads_dir) {
                eprintln!("ERROR: failed creating {}: {}", payloads_dir.display(), e);
                return ExitCode::from(1);
            }
            let dest = payloads_dir.join(name);
            if let Err(e) = fs::copy(&src, &dest) {
                eprintln!("ERROR: copy failed: {}", e);
                return ExitCode::from(1);
            }
            if let Ok(meta) = fs::metadata(&dest) {
                let mut perms = meta.permissions();
                perms.set_mode(0o755);
                let _ = fs::set_permissions(&dest, perms);
            }
            let payloads = scan_payloads(&payloads_dir);
            let flatpaks = scan_flatpaks(&nest_path);
            let _ = write_state(&nest_path, &payloads, &flatpaks);
            println!("plumage: installed payload -> {}", dest.display());
            ExitCode::SUCCESS
        }
        "remove-payload" => {
            let name = match positional.get(1) {
                Some(n) => n,
                None => {
                    eprintln!("ERROR: remove-payload requires a payload filename");
                    return ExitCode::from(1);
                }
            };
            if name.contains('/') || name.contains("..") {
                eprintln!("ERROR: invalid payload name '{}'", name);
                return ExitCode::from(1);
            }
            let target = payloads_dir.join(name);
            if !target.exists() {
                eprintln!("ERROR: payload not found: {}", target.display());
                return ExitCode::from(1);
            }
            if let Err(e) = fs::remove_file(&target) {
                eprintln!("ERROR: remove failed: {}", e);
                return ExitCode::from(1);
            }
            let payloads = scan_payloads(&payloads_dir);
            let flatpaks = scan_flatpaks(&nest_path);
            let _ = write_state(&nest_path, &payloads, &flatpaks);
            println!("plumage: removed payload '{}'", name);
            ExitCode::SUCCESS
        }
        _ => {
            print_usage();
            ExitCode::from(1)
        }
    }
}
