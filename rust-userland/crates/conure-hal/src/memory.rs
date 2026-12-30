use std::fs;
use std::io;

#[derive(Debug, Clone, Copy)]
pub struct MemStats {
    pub total_kib: u64,
    pub available_kib: u64,
    pub swap_total_kib: u64,
    pub swap_free_kib: u64,
}

impl MemStats {
    pub fn read() -> io::Result<Self> {
        let raw = fs::read_to_string("/proc/meminfo")?;
        Ok(Self::parse(&raw))
    }

    pub fn parse(meminfo: &str) -> Self {
        let mut total_kib = 0;
        let mut available_kib = 0;
        let mut swap_total_kib = 0;
        let mut swap_free_kib = 0;

        for line in meminfo.lines() {
            let mut parts = line.split_whitespace();
            let key = match parts.next() {
                Some(k) => k,
                None => continue,
            };
            let val: u64 = parts
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            match key {
                "MemTotal:" => total_kib = val,
                "MemAvailable:" => available_kib = val,
                "SwapTotal:" => swap_total_kib = val,
                "SwapFree:" => swap_free_kib = val,
                _ => {}
            }
        }

        Self {
            total_kib,
            available_kib,
            swap_total_kib,
            swap_free_kib,
        }
    }

    pub fn used_kib(&self) -> u64 {
        self.total_kib.saturating_sub(self.available_kib)
    }

    pub fn used_mib(&self) -> u64 {
        self.used_kib() / 1024
    }

    pub fn total_mib(&self) -> u64 {
        self.total_kib / 1024
    }

    pub fn available_mib(&self) -> u64 {
        self.available_kib / 1024
    }

    pub fn within_budget(&self, budget_mib: u64) -> bool {
        self.used_mib() < budget_mib
    }
}
