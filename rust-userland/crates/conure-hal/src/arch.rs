use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub arch: String,
    pub vendor: String,
    pub model: String,
    pub logical_cores: usize,
    pub microcode_hint: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootFirmware {
    Uefi,
    Bios,
    DeviceTree,
}

impl BootFirmware {
    pub fn as_str(&self) -> &'static str {
        match self {
            BootFirmware::Uefi => "uefi",
            BootFirmware::Bios => "bios",
            BootFirmware::DeviceTree => "device-tree",
        }
    }
}

#[derive(Debug, Clone)]
pub struct KernelFeatures {
    pub release: String,
    pub ntsync_loaded: bool,
    pub binder_loaded: bool,
}

pub trait ArchProvider: Send + Sync {
    fn codename(&self) -> &'static str;
    fn target_arch(&self) -> &'static str;
    fn cpu_info(&self) -> CpuInfo;
    fn firmware(&self) -> BootFirmware;
    fn kernel_features(&self) -> KernelFeatures;
    fn recommended_hidpi_scale(&self) -> f32;
}

pub fn count_logical_cores() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

pub fn read_kernel_release() -> String {
    if let Ok(raw) = fs::read_to_string("/proc/sys/kernel/osrelease") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "unknown".to_string()
}

pub fn probe_kernel_features() -> KernelFeatures {
    KernelFeatures {
        release: read_kernel_release(),
        ntsync_loaded: Path::new("/sys/module/ntsync").exists(),
        binder_loaded: Path::new("/sys/module/binder_linux").exists(),
    }
}

pub fn detect_firmware_common() -> BootFirmware {
    if Path::new("/sys/firmware/efi").exists() {
        BootFirmware::Uefi
    } else if Path::new("/proc/device-tree").exists() {
        BootFirmware::DeviceTree
    } else {
        BootFirmware::Bios
    }
}

pub struct GenericArchProvider;

impl ArchProvider for GenericArchProvider {
    fn codename(&self) -> &'static str {
        "Plume"
    }

    fn target_arch(&self) -> &'static str {
        std::env::consts::ARCH
    }

    fn cpu_info(&self) -> CpuInfo {
        CpuInfo {
            arch: self.target_arch().to_string(),
            vendor: "generic".to_string(),
            model: "unknown".to_string(),
            logical_cores: count_logical_cores(),
            microcode_hint: "none".to_string(),
        }
    }

    fn firmware(&self) -> BootFirmware {
        detect_firmware_common()
    }

    fn kernel_features(&self) -> KernelFeatures {
        probe_kernel_features()
    }

    fn recommended_hidpi_scale(&self) -> f32 {
        1.0
    }
}
