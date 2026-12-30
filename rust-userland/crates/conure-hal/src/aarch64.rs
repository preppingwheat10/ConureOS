use crate::arch::{
    count_logical_cores, detect_firmware_common, probe_kernel_features, ArchProvider, BootFirmware,
    CpuInfo, KernelFeatures,
};
use std::fs;

/// Hardware abstraction provider for future ConureOS v0.2 "Talon" (aarch64).
pub struct Aarch64Provider;

impl ArchProvider for Aarch64Provider {
    fn codename(&self) -> &'static str {
        "Talon"
    }

    fn target_arch(&self) -> &'static str {
        "aarch64"
    }

    fn cpu_info(&self) -> CpuInfo {
        let model = fs::read_to_string("/proc/device-tree/model")
            .ok()
            .map(|s| s.trim_matches('\0').trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "aarch64 SoC".to_string());

        let vendor = if model.to_lowercase().contains("apple") {
            "apple"
        } else if model.to_lowercase().contains("qualcomm") || model.to_lowercase().contains("snapdragon") {
            "qualcomm"
        } else if model.to_lowercase().contains("raspberry") {
            "broadcom"
        } else {
            "arm"
        };

        CpuInfo {
            arch: "aarch64".to_string(),
            vendor: vendor.to_string(),
            model,
            logical_cores: count_logical_cores(),
            microcode_hint: "dt-firmware".to_string(),
        }
    }

    fn firmware(&self) -> BootFirmware {
        detect_firmware_common()
    }

    fn kernel_features(&self) -> KernelFeatures {
        probe_kernel_features()
    }

    fn recommended_hidpi_scale(&self) -> f32 {
        1.5
    }
}
