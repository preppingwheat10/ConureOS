use conure_hal::memory::MemStats;
use conure_hal::storage::{nest_dir_from_env, nest_state_path_from_env};
use conure_hal::thermal::read_thermal_zones;
use conure_hal::{current_arch_provider, IDLE_RAM_BUDGET_MIB};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, ExitCode};

fn print_usage() {
    eprintln!("Usage: roost <dashboard|status|health|launch <cmd>>");
}

fn read_unleash_overrides() -> Vec<String> {
    let content = fs::read_to_string("/etc/conureos/unleash.state").unwrap_or_default();
    let mut disabled = Vec::new();
    for line in content.lines() {
        if let Some((k, v)) = line.split_once('=') {
            if v.trim().starts_with("off") {
                disabled.push(k.trim().to_string());
            }
        }
    }
    disabled
}

fn render_bar(used: u64, budget: u64, width: usize) -> String {
    let ratio = (used as f64 / budget.max(1) as f64).clamp(0.0, 1.0);
    let filled = (ratio * width as f64).round() as usize;
    format!(
        "[{}{}]",
        "#".repeat(filled),
        "-".repeat(width.saturating_sub(filled))
    )
}

fn print_status() {
    let hal = current_arch_provider();
    let cpu = hal.cpu_info();
    let kfeat = hal.kernel_features();
    let mem = MemStats::read().unwrap_or(MemStats {
        total_kib: 0,
        available_kib: 0,
        swap_total_kib: 0,
        swap_free_kib: 0,
    });
    let nest_dir = nest_dir_from_env();
    let nest_state = nest_state_path_from_env();
    let nest_ok = Path::new(&nest_dir).join("apps").is_dir();
    let overrides = read_unleash_overrides();
    let zones = read_thermal_zones();

    let used_mib = mem.used_mib();
    let budget_ok = if mem.within_budget(IDLE_RAM_BUDGET_MIB) {
        "PASS"
    } else {
        "OVER"
    };

    println!("==============================================================");
    println!("  ConureOS v0.1 \"{}\" ({}) — roost status", hal.codename(), cpu.arch);
    println!("==============================================================");
    println!(
        "  CPU      : {} ({} threads, {})",
        cpu.model, cpu.logical_cores, cpu.microcode_hint
    );
    println!(
        "  Kernel   : {} (ntsync={}, binder_linux={})",
        kfeat.release, kfeat.ntsync_loaded, kfeat.binder_loaded
    );
    println!(
        "  RAM      : {} MiB / {} MiB total  {}  budget <{} MiB [{}]",
        used_mib,
        mem.total_mib(),
        render_bar(used_mib, IDLE_RAM_BUDGET_MIB, 20),
        IDLE_RAM_BUDGET_MIB,
        budget_ok
    );
    println!(
        "  Nest     : {} ({}) | state={}",
        nest_dir,
        if nest_ok { "ready" } else { "unmounted" },
        if Path::new(&nest_state).exists() {
            "present"
        } else {
            "pending"
        }
    );
    println!(
        "  Security : overrides={}",
        if overrides.is_empty() {
            "none (all defaults active)".to_string()
        } else {
            overrides.join(", ")
        }
    );
    if !zones.is_empty() {
        let summary: Vec<String> = zones
            .iter()
            .take(3)
            .map(|z| format!("{}:{:.1}C", z.zone_type, z.temp_celsius))
            .collect();
        println!("  Thermals : {}", summary.join("  "));
    }
    println!("==============================================================");
}

fn run_dashboard() {
    loop {
        print!("\x1b[2J\x1b[H");
        print_status();
        println!("  Actions:");
        println!("    [1] conure-sense      [2] plumage list     [3] unleash status");
        println!("    [4] beak-sync status  [5] molt list        [r] refresh   [q] quit");
        print!("  Select > ");
        let _ = io::stdout().flush();

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            break;
        }
        match line.trim() {
            "1" => {
                let _ = Command::new("conure-sense").status();
                pause_prompt();
            }
            "2" => {
                let _ = Command::new("plumage").arg("list").status();
                pause_prompt();
            }
            "3" => {
                let _ = Command::new("unleash").arg("status").status();
                pause_prompt();
            }
            "4" => {
                let _ = Command::new("beak-sync").arg("status").status();
                pause_prompt();
            }
            "5" => {
                let _ = Command::new("molt").arg("list").status();
                pause_prompt();
            }
            "r" | "" => continue,
            "q" | "Q" => break,
            other => {
                eprintln!("Unknown choice '{}'", other);
                pause_prompt();
            }
        }
    }
}

fn pause_prompt() {
    print!("\nPress Enter to return...");
    let _ = io::stdout().flush();
    let mut discard = String::new();
    let _ = io::stdin().read_line(&mut discard);
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("status");

    match cmd {
        "status" => {
            print_status();
            ExitCode::SUCCESS
        }
        "dashboard" => {
            run_dashboard();
            ExitCode::SUCCESS
        }
        "health" => {
            let mem = match MemStats::read() {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("ERROR: cannot read /proc/meminfo: {}", e);
                    return ExitCode::from(1);
                }
            };
            let within = mem.within_budget(IDLE_RAM_BUDGET_MIB);
            println!(
                "health: used_mib={} budget_mib={} status={}",
                mem.used_mib(),
                IDLE_RAM_BUDGET_MIB,
                if within { "PASS" } else { "OVER_BUDGET" }
            );
            if within {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        "launch" => {
            if args.len() < 2 {
                eprintln!("ERROR: launch requires a command");
                return ExitCode::from(1);
            }
            match Command::new(&args[1]).args(&args[2..]).status() {
                Ok(st) => ExitCode::from(st.code().unwrap_or(1) as u8),
                Err(e) => {
                    eprintln!("ERROR: failed launching '{}': {}", args[1], e);
                    ExitCode::from(1)
                }
            }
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
