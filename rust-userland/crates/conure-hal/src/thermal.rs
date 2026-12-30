use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ThermalZone {
    pub name: String,
    pub zone_type: String,
    pub temp_celsius: f32,
}

pub fn read_thermal_zones() -> Vec<ThermalZone> {
    let mut zones = Vec::new();
    let base = Path::new("/sys/class/thermal");
    let entries = match fs::read_dir(base) {
        Ok(e) => e,
        Err(_) => return zones,
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("thermal_zone") {
            continue;
        }
        let path = entry.path();
        let zone_type = fs::read_to_string(path.join("type"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "unknown".to_string());
        let raw_temp = fs::read_to_string(path.join("temp"))
            .ok()
            .and_then(|s| s.trim().parse::<i64>().ok());
        if let Some(millideg) = raw_temp {
            zones.push(ThermalZone {
                name,
                zone_type,
                temp_celsius: (millideg as f32) / 1000.0,
            });
        }
    }

    zones.sort_by(|a, b| a.name.cmp(&b.name));
    zones
}
