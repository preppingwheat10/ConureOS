use conure_hal::json::escape;
use conure_hal::memory::MemStats;
use conure_hal::storage::nest_dir_from_env;
use conure_hal::time::now_rfc3339;
use conure_hal::IDLE_RAM_BUDGET_MIB;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode};

fn print_usage() {
    eprintln!(
        "Usage: chirp <send <title> <body>|alert <title> <body>|status-json|watch-ram [threshold_mib]|security-status|autopsy <unit-or-pid> [--dry-run]>"
    );
}

fn append_event_log(level: &str, title: &str, body: &str) {
    let log_dir = Path::new("/var/log/conureos");
    if fs::create_dir_all(log_dir).is_err() {
        return;
    }
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_dir.join("chirp.log"))
    {
        let _ = writeln!(file, "{} [{}] {}: {}", now_rfc3339(), level, title, body);
    }
}

fn notify(urgency: &str, title: &str, body: &str) {
    append_event_log(urgency, title, body);
    let sent = Command::new("notify-send")
        .args(["-u", urgency, "-a", "ConureOS", title, body])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !sent {
        println!("[{}] {}: {}", urgency.to_uppercase(), title, body);
    }
}

fn disabled_security_layers() -> Vec<String> {
    let content = fs::read_to_string("/etc/conureos/unleash.state").unwrap_or_default();
    let mut out = Vec::new();
    for line in content.lines() {
        if let Some((k, v)) = line.split_once('=') {
            if v.trim().starts_with("off") {
                out.push(k.trim().to_string());
            }
        }
    }
    out
}

fn collect_trace_lines(target: &str) -> String {
    let is_pid = target.chars().all(|c| c.is_ascii_digit()) && !target.is_empty();
    let raw = if is_pid {
        Command::new("coredumpctl")
            .args(["info", target, "--no-pager"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default()
    } else {
        Command::new("journalctl")
            .args(["-u", target, "-n", "50", "--no-pager"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default()
    };

    // Enforce strict 50-line read-only cap
    let lines: Vec<&str> = raw.lines().collect();
    let start = lines.len().saturating_sub(50);
    lines[start..].join("\n")
}

fn local_autopsy_summary(target: &str, trace: &str) -> String {
    let signal = trace
        .lines()
        .find(|l| l.contains("Signal:") || l.contains("SIG") || l.contains("status="))
        .map(|l| l.trim())
        .unwrap_or("No explicit signal found in last 50 log lines");
    let frame = trace
        .lines()
        .find(|l| l.trim_start().starts_with('#') || l.contains("Stack trace"))
        .map(|l| l.trim())
        .unwrap_or("No stack frame captured");
    let suggested = if target.chars().all(|c| c.is_ascii_digit()) && !target.is_empty() {
        format!("coredumpctl info {target} --no-pager")
    } else {
        format!("journalctl -u {target} -n 50 --no-pager")
    };
    format!(
        "=== chirp autopsy (offline local summary) ===\n\
         Target : {target}\n\
         Signal : {signal}\n\
         Frame  : {frame}\n\
         Inspect: {suggested}\n\
         (Tip: export CHIRP_API_URL and CHIRP_API_KEY for AI 3-line diagnosis; never auto-executes.)"
    )
}

fn extract_json_content(body: &str) -> Option<String> {
    let marker = "\"content\":\"";
    let start = body.find(marker)? + marker.len();
    let rest = &body[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => break,
            },
            '"' => break,
            c => out.push(c),
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn run_autopsy(target: &str, dry_run: bool) -> ExitCode {
    if dry_run {
        println!("[dry-run] chirp autopsy: would read last 50 lines (read-only) for '{target}'");
        println!(
            "[dry-run] endpoint: {}",
            env::var("CHIRP_API_URL")
                .unwrap_or_else(|_| "(unset -> offline signal/frame summary)".to_string())
        );
        println!("[dry-run] output mode: print 3-line diagnosis + suggested command (never auto-executes)");
        return ExitCode::SUCCESS;
    }

    let trace = collect_trace_lines(target);
    let api_url = env::var("CHIRP_API_URL").ok().filter(|s| !s.is_empty());
    let api_key = env::var("CHIRP_API_KEY").ok().filter(|s| !s.is_empty());

    if let (Some(url), Some(key)) = (api_url, api_key) {
        if !trace.is_empty() {
            let prompt = format!(
                "Analyze this Linux crash trace in at most 3 plain-English lines and print 1 suggested read-only diagnostic command. Never tell the user to blindly disable security.\n\n{trace}"
            );
            let model = env::var("CHIRP_MODEL").unwrap_or_else(|_| "openai/gpt-4o-mini".to_string());
            let payload = format!(
                "{{\"model\":\"{}\",\"messages\":[{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
                escape(&model),
                escape(&prompt)
            );
            let resp = Command::new("curl")
                .args([
                    "-sS",
                    "--max-time",
                    "12",
                    "-X",
                    "POST",
                    &url,
                    "-H",
                    "Content-Type: application/json",
                    "-H",
                    &format!("Authorization: Bearer {key}"),
                    "-d",
                    &payload,
                ])
                .output();
            if let Ok(out) = resp {
                if out.status.success() {
                    let body = String::from_utf8_lossy(&out.stdout);
                    if let Some(diagnosis) = extract_json_content(&body) {
                        println!("=== chirp autopsy ({target}) ===\n{diagnosis}");
                        return ExitCode::SUCCESS;
                    }
                }
            }
        }
    }

    println!("{}", local_autopsy_summary(target, &trace));
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("status-json");

    match cmd {
        "send" | "alert" => {
            if args.len() < 3 {
                eprintln!("ERROR: {} requires <title> <body>", cmd);
                return ExitCode::from(1);
            }
            let urgency = if cmd == "alert" { "critical" } else { "normal" };
            notify(urgency, &args[1], &args[2..].join(" "));
            ExitCode::SUCCESS
        }
        "autopsy" => {
            let mut dry_run = false;
            let mut target = String::new();
            for arg in args.iter().skip(1) {
                match arg.as_str() {
                    "--dry-run" => dry_run = true,
                    "-h" | "--help" => {
                        eprintln!("Usage: chirp autopsy <unit-or-coredump-pid> [--dry-run]");
                        return ExitCode::SUCCESS;
                    }
                    other => {
                        if target.is_empty() {
                            target = other.to_string();
                        }
                    }
                }
            }
            if target.is_empty() {
                if dry_run {
                    target = "sample-app.service".to_string();
                } else {
                    eprintln!("ERROR: autopsy requires <unit-or-coredump-pid>");
                    return ExitCode::from(1);
                }
            }
            run_autopsy(&target, dry_run)
        }
        "status-json" => {
            let mem = MemStats::read().unwrap_or(MemStats {
                total_kib: 0,
                available_kib: 0,
                swap_total_kib: 0,
                swap_free_kib: 0,
            });
            let used = mem.used_mib();
            let nest_ready = Path::new(&nest_dir_from_env()).join("apps").is_dir();
            let off = disabled_security_layers();

            let (class, badge) = if used >= IDLE_RAM_BUDGET_MIB {
                ("crit", "RAM!")
            } else if !off.is_empty() {
                ("warn", "UNLEASH")
            } else if !nest_ready {
                ("warn", "NO-NEST")
            } else {
                ("ok", "PLUME")
            };

            let text = if off.is_empty() {
                format!("{} {}M", badge, used)
            } else {
                format!("{}({}) {}M", badge, off.len(), used)
            };
            let tooltip = format!(
                "ConureOS v0.1.5 Plume | RAM: {} / {} MiB | Nest: {} | Overrides: {}",
                used,
                IDLE_RAM_BUDGET_MIB,
                if nest_ready { "mounted" } else { "missing" },
                if off.is_empty() {
                    "none".to_string()
                } else {
                    off.join(",")
                }
            );
            println!(
                "{{\"text\": \"{}\", \"tooltip\": \"{}\", \"class\": \"{}\"}}",
                escape(&text),
                escape(&tooltip),
                class
            );
            ExitCode::SUCCESS
        }
        "watch-ram" => {
            let threshold: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(900);
            match MemStats::read() {
                Ok(mem) => {
                    let used = mem.used_mib();
                    if used >= threshold {
                        notify(
                            "critical",
                            "ConureOS RAM Alert",
                            &format!(
                                "Active memory {} MiB reached threshold {} MiB (budget < {} MiB)",
                                used, threshold, IDLE_RAM_BUDGET_MIB
                            ),
                        );
                        ExitCode::from(2)
                    } else {
                        println!("chirp: RAM ok ({} MiB < {} MiB)", used, threshold);
                        ExitCode::SUCCESS
                    }
                }
                Err(e) => {
                    eprintln!("ERROR: cannot read /proc/meminfo: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        "security-status" => {
            let off = disabled_security_layers();
            if off.is_empty() {
                println!("chirp: all default security layers active.");
            } else {
                println!("chirp: active unleash overrides: {}", off.join(", "));
            }
            ExitCode::SUCCESS
        }
        "-h" | "--help" => {
            print_usage();
            ExitCode::SUCCESS
        }
        _ => {
            print_usage();
            ExitCode::from(1)
        }
    }
}
