use crate::arch::{
    count_logical_cores, detect_firmware_common, probe_kernel_features, ArchProvider, BootFirmware,
    CpuInfo, KernelFeatures,
};
use std::fs;

pub struct X86_64Provider;

impl ArchProvider for X86_64Provider {
    fn codename(&self) -> &'static str {
        "Plume"
    }

    fn target_arch(&self) -> &'static str {
        "x86_64"
    }

    fn cpu_info(&self) -> CpuInfo {
        let content = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let mut vendor = String::from("unknown");
        let mut model = String::from("x86_64 CPU");

        for line in content.lines() {
            if let Some(val) = line.strip_prefix("vendor_id") {
                if let Some((_, v)) = val.split_once(':') {
                    vendor = v.trim().to_string();
                }
            } else if let Some(val) = line.strip_prefix("model name") {
                if let Some((_, v)) = val.split_once(':') {
                    model = v.trim().to_string();
                    break;
                }
            }
        }

        let microcode_hint = if vendor.contains("AMD") {
            "amd-ucode"
        } else if vendor.contains("Intel") {
            "intel-ucode"
        } else {
            "none"
        };

        CpuInfo {
            arch: "x86_64".to_string(),
            vendor,
            model,
            logical_cores: count_logical_cores(),
            microcode_hint: microcode_hint.to_string(),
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
