use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStats {
    pub cpu: CpuStats,
    pub memory: MemoryStats,
    pub disk: Vec<DiskStats>,
    pub battery: Option<BatteryStats>,
    pub temperature: Option<TemperatureStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuStats {
    pub usage_percent: f32,
    pub cores: u32,
    pub frequency_mhz: f32,
    pub history: VecDeque<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
    pub total_mb: u64,
    pub used_mb: u64,
    pub available_mb: u64,
    pub percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskStats {
    pub mount_point: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryStats {
    pub percent: f32,
    pub time_to_empty: Option<String>,
    pub time_to_full: Option<String>,
    pub health: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemperatureStats {
    pub cpu_temp_celsius: Option<f32>,
    pub gpu_temp_celsius: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerStats {
    pub total_containers: u32,
    pub running_containers: u32,
    pub paused_containers: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitStats {
    pub total_repos: u32,
    pub repos_with_changes: u32,
}

impl Default for SystemStats {
    fn default() -> Self {
        Self {
            cpu: CpuStats {
                usage_percent: 0.0,
                cores: num_cpus::get() as u32,
                frequency_mhz: 0.0,
                history: VecDeque::with_capacity(60),
            },
            memory: MemoryStats {
                total_mb: 0,
                used_mb: 0,
                available_mb: 0,
                percent: 0.0,
            },
            disk: vec![],
            battery: None,
            temperature: None,
        }
    }
}
