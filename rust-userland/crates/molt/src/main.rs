use conure_hal::storage::nest_dir_from_env;
use conure_hal::time::now_rfc3339;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn print_usage() {
    eprintln!("Usage: molt <trash <path>|list|restore <id>|empty|info> [--nest-dir <path>]");
}

fn percent_encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn percent_decode_path(encoded: &str) -> String {
    let bytes = encoded.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    if src.is_dir() {
        copy_dir_recursive(src, dst)?;
        fs::remove_dir_all(src)?;
    } else {
        fs::copy(src, dst)?;
        fs::remove_file(src)?;
    }
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn unique_id(files_dir: &Path, info_dir: &Path, base: &str) -> String {
    let candidate = base.to_string();
    if !files_dir.join(&candidate).exists()
        && !info_dir.join(format!("{candidate}.trashinfo")).exists()
    {
        return candidate;
    }
    let mut n = 2usize;
    loop {
        let next = format!("{base}.{n}");
        if !files_dir.join(&next).exists() && !info_dir.join(format!("{next}.trashinfo")).exists() {
            return next;
        }
        n += 1;
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return ExitCode::from(1);
    }

    let mut nest_dir = nest_dir_from_env();
    let mut pos = Vec::new();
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
                pos.push(other.to_string());
                i += 1;
            }
        }
    }

    let trash_root = PathBuf::from(&nest_dir).join("molt-meta");
    let info_dir = trash_root.join("info");
    let files_dir = trash_root.join("files");
    if let Err(e) = fs::create_dir_all(&info_dir).and_then(|_| fs::create_dir_all(&files_dir)) {
        eprintln!("ERROR: cannot prepare {}: {}", trash_root.display(), e);
        return ExitCode::from(1);
    }

    let cmd = pos.first().map(|s| s.as_str()).unwrap_or("list");
    match cmd {
        "trash" => {
            let raw = match pos.get(1) {
                Some(p) => PathBuf::from(p),
                None => {
                    eprintln!("ERROR: trash requires a target path");
                    return ExitCode::from(1);
                }
            };
            let abs = match fs::canonicalize(&raw) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("ERROR: cannot resolve '{}': {}", raw.display(), e);
                    return ExitCode::from(1);
                }
            };
            let base = abs
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("item");
            let id = unique_id(&files_dir, &info_dir, base);
            let dst = files_dir.join(&id);
            let info_path = info_dir.join(format!("{id}.trashinfo"));
            let info_body = format!(
                "[Trash Info]\nPath={}\nDeletionDate={}\n",
                percent_encode_path(&abs.to_string_lossy()),
                now_rfc3339()
            );
            if let Err(e) = fs::write(&info_path, info_body) {
                eprintln!("ERROR: failed writing trashinfo: {}", e);
                return ExitCode::from(1);
            }
            if let Err(e) = move_path(&abs, &dst) {
                let _ = fs::remove_file(&info_path);
                eprintln!("ERROR: failed moving item to molt-meta: {}", e);
                return ExitCode::from(1);
            }
            println!("molt: trashed '{}' as id '{}'", abs.display(), id);
            ExitCode::SUCCESS
        }
        "list" | "info" => {
            let mut entries = Vec::new();
            if let Ok(rd) = fs::read_dir(&info_dir) {
                for ent in rd.flatten() {
                    let name = ent.file_name().to_string_lossy().to_string();
                    if let Some(id) = name.strip_suffix(".trashinfo") {
                        let content = fs::read_to_string(ent.path()).unwrap_or_default();
                        let mut orig = String::new();
                        let mut date = String::new();
                        for line in content.lines() {
                            if let Some(p) = line.strip_prefix("Path=") {
                                orig = percent_decode_path(p);
                            } else if let Some(d) = line.strip_prefix("DeletionDate=") {
                                date = d.to_string();
                            }
                        }
                        entries.push((id.to_string(), date, orig));
                    }
                }
            }
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            if cmd == "info" {
                println!(
                    "molt-meta: {} | entries: {}",
                    trash_root.display(),
                    entries.len()
                );
            } else if entries.is_empty() {
                println!("molt: trash is empty ({})", trash_root.display());
            } else {
                for (id, date, orig) in entries {
                    println!("{}\t{}\t{}", id, date, orig);
                }
            }
            ExitCode::SUCCESS
        }
        "restore" => {
            let id = match pos.get(1) {
                Some(s) => s,
                None => {
                    eprintln!("ERROR: restore requires a trash id");
                    return ExitCode::from(1);
                }
            };
            let info_path = info_dir.join(format!("{id}.trashinfo"));
            let src = files_dir.join(id);
            let content = match fs::read_to_string(&info_path) {
                Ok(c) => c,
                Err(_) => {
                    eprintln!("ERROR: trash id '{}' not found", id);
                    return ExitCode::from(1);
                }
            };
            let orig = content
                .lines()
                .find_map(|l| l.strip_prefix("Path="))
                .map(percent_decode_path)
                .unwrap_or_default();
            if orig.is_empty() {
                eprintln!("ERROR: missing Path in {}", info_path.display());
                return ExitCode::from(1);
            }
            let dst = PathBuf::from(&orig);
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = move_path(&src, &dst) {
                eprintln!("ERROR: restore failed: {}", e);
                return ExitCode::from(1);
            }
            let _ = fs::remove_file(&info_path);
            println!("molt: restored '{}' -> '{}'", id, dst.display());
            ExitCode::SUCCESS
        }
        "empty" => {
            let mut removed = 0usize;
            for dir in [&files_dir, &info_dir] {
                if let Ok(rd) = fs::read_dir(dir) {
                    for ent in rd.flatten() {
                        let p = ent.path();
                        let res = if p.is_dir() {
                            fs::remove_dir_all(&p)
                        } else {
                            fs::remove_file(&p)
                        };
                        if res.is_ok() {
                            removed += 1;
                        }
                    }
                }
            }
            println!("molt: emptied {} item(s) from {}", removed, trash_root.display());
            ExitCode::SUCCESS
        }
        _ => {
            print_usage();
            ExitCode::from(1)
        }
    }
}
