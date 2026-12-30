use conure_hal::current_arch_provider;
use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::ExitCode;

const IPC_MAGIC: &[u8; 6] = b"i3-ipc";
const IPC_RUN_COMMAND: u32 = 0;
const IPC_GET_OUTPUTS: u32 = 3;
const IPC_GET_WORKSPACES: u32 = 1;

fn print_usage() {
    eprintln!(
        "Usage: wingspan <status|outputs|workspaces|scale <output> <factor>|power <output> <on|off>|cmd <swaymsg>>"
    );
}

fn sway_ipc(msg_type: u32, payload: &str) -> Result<String, String> {
    let sock_path = env::var("SWAYSOCK")
        .map_err(|_| "SWAYSOCK not set (run inside an active Sway session)".to_string())?;
    let mut stream = UnixStream::connect(&sock_path)
        .map_err(|e| format!("failed connecting to {}: {}", sock_path, e))?;

    let payload_bytes = payload.as_bytes();
    let mut frame = Vec::with_capacity(14 + payload_bytes.len());
    frame.extend_from_slice(IPC_MAGIC);
    frame.extend_from_slice(&(payload_bytes.len() as u32).to_ne_bytes());
    frame.extend_from_slice(&msg_type.to_ne_bytes());
    frame.extend_from_slice(payload_bytes);

    stream
        .write_all(&frame)
        .map_err(|e| format!("failed writing IPC frame: {}", e))?;

    let mut header = [0u8; 14];
    stream
        .read_exact(&mut header)
        .map_err(|e| format!("failed reading IPC header: {}", e))?;
    if &header[0..6] != IPC_MAGIC {
        return Err("invalid IPC magic in Sway response".to_string());
    }
    let len = u32::from_ne_bytes([header[6], header[7], header[8], header[9]]) as usize;
    let mut body = vec![0u8; len];
    stream
        .read_exact(&mut body)
        .map_err(|e| format!("failed reading IPC payload: {}", e))?;
    Ok(String::from_utf8_lossy(&body).to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("status");

    match cmd {
        "-h" | "--help" => {
            print_usage();
            ExitCode::SUCCESS
        }
        "status" => {
            let hal = current_arch_provider();
            let cpu = hal.cpu_info();
            println!(
                "wingspan: arch={} codename={} firmware={} recommended_scale={:.2}",
                cpu.arch,
                hal.codename(),
                hal.firmware().as_str(),
                hal.recommended_hidpi_scale()
            );
            match env::var("SWAYSOCK") {
                Ok(sock) => println!("sway_ipc: connected socket={}", sock),
                Err(_) => println!("sway_ipc: offline (no SWAYSOCK)"),
            }
            ExitCode::SUCCESS
        }
        "outputs" => match sway_ipc(IPC_GET_OUTPUTS, "") {
            Ok(json) => {
                println!("{}", json);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ERROR: {}", e);
                ExitCode::from(1)
            }
        },
        "workspaces" => match sway_ipc(IPC_GET_WORKSPACES, "") {
            Ok(json) => {
                println!("{}", json);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ERROR: {}", e);
                ExitCode::from(1)
            }
        },
        "scale" => {
            if args.len() < 3 {
                eprintln!("ERROR: scale requires <output> <factor>");
                return ExitCode::from(1);
            }
            let factor: f32 = match args[2].parse() {
                Ok(f) if (0.5..=4.0).contains(&f) => f,
                _ => {
                    eprintln!("ERROR: scale factor must be between 0.5 and 4.0");
                    return ExitCode::from(1);
                }
            };
            let sway_cmd = format!("output {} scale {:.2}", args[1], factor);
            match sway_ipc(IPC_RUN_COMMAND, &sway_cmd) {
                Ok(resp) => {
                    println!("{}", resp);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ERROR: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        "power" => {
            if args.len() < 3 || !matches!(args[2].as_str(), "on" | "off") {
                eprintln!("ERROR: power requires <output> <on|off>");
                return ExitCode::from(1);
            }
            let sway_cmd = format!("output {} power {}", args[1], args[2]);
            match sway_ipc(IPC_RUN_COMMAND, &sway_cmd) {
                Ok(resp) => {
                    println!("{}", resp);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ERROR: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        "cmd" => {
            if args.len() < 2 {
                eprintln!("ERROR: cmd requires a sway command string");
                return ExitCode::from(1);
            }
            let joined = args[1..].join(" ");
            match sway_ipc(IPC_RUN_COMMAND, &joined) {
                Ok(resp) => {
                    println!("{}", resp);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ERROR: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        _ => {
            print_usage();
            ExitCode::from(1)
        }
    }
}
