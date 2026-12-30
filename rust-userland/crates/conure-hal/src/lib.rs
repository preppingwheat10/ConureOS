//! Shared Hardware Abstraction Layer for ConureOS.
//!
//! Provides portable traits and zero-dependency std implementations for
//! `x86_64` (v0.1 "Plume") and `aarch64` (v0.2 "Talon").

pub mod arch;
pub mod json;
pub mod memory;
pub mod storage;
pub mod thermal;
pub mod time;

#[cfg(target_arch = "x86_64")]
pub mod x86_64;

#[cfg(target_arch = "aarch64")]
pub mod aarch64;

pub const IDLE_RAM_BUDGET_MIB: u64 = 1024;
pub const DEFAULT_NEST_DIR: &str = "/mnt/nest";
pub const DEFAULT_NEST_STATE_PATH: &str = "/run/conure-nest.json";
pub const ROOT_LABEL: &str = "ConureRoot";
pub const NEST_LABEL: &str = "ConureNest";

pub fn current_arch_provider() -> Box<dyn arch::ArchProvider> {
    #[cfg(target_arch = "x86_64")]
    {
        Box::new(x86_64::X86_64Provider)
    }
    #[cfg(target_arch = "aarch64")]
    {
        Box::new(aarch64::Aarch64Provider)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        Box::new(arch::GenericArchProvider)
    }
}
