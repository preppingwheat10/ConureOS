use crate::json::escape;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct NestState {
    pub mounted: bool,
    pub mount_path: String,
    pub source: String,
    pub uuid: String,
    pub ringband_verified: bool,
    pub updated_at: String,
}

impl NestState {
    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"mounted\": {},\n  \"mount_path\": \"{}\",\n  \"source\": \"{}\",\n  \"uuid\": \"{}\",\n  \"ringband_verified\": {},\n  \"updated_at\": \"{}\"\n}}\n",
            self.mounted,
            escape(&self.mount_path),
            escape(&self.source),
            escape(&self.uuid),
            self.ringband_verified,
            escape(&self.updated_at),
        )
    }

    pub fn write_atomic(&self, target: &Path) -> io::Result<()> {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = target.with_extension("json.tmp");
        fs::write(&tmp, self.to_json())?;
        fs::rename(&tmp, target)?;
        Ok(())
    }
}

pub fn nest_dir_from_env() -> String {
    std::env::var("CONURE_NEST_DIR")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| crate::DEFAULT_NEST_DIR.to_string())
}

pub fn nest_state_path_from_env() -> String {
    std::env::var("CONURE_NEST_STATE")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| crate::DEFAULT_NEST_STATE_PATH.to_string())
}

pub fn is_path_mounted(target: &Path) -> bool {
    let target_str = target.to_string_lossy();
    let mounts = match fs::read_to_string("/proc/self/mounts") {
        Ok(m) => m,
        Err(_) => return false,
    };
    for line in mounts.lines() {
        let mut fields = line.split_whitespace();
        let _dev = fields.next();
        if let Some(mnt) = fields.next() {
            if mnt == target_str.as_ref() {
                return true;
            }
        }
    }
    false
}
