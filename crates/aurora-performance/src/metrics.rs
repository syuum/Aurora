use sysinfo::System;

pub struct MetricsCollector {
    sys: System,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            sys: System::new_all(),
        }
    }

    pub fn collect(&mut self) {
        self.sys.refresh_all();
    }

    pub fn get_cpu_usage(&self) -> f32 {
        self.sys.global_cpu_info().cpu_usage()
    }

    pub fn get_memory_usage(&self) -> MemoryMetrics {
        let total = self.sys.total_memory();
        let used = self.sys.used_memory();
        let available = self.sys.available_memory();

        MemoryMetrics {
            total_mb: (total / 1024) as f32,
            used_mb: (used / 1024) as f32,
            available_mb: (available / 1024) as f32,
            usage_percent: ((used as f32) / (total as f32)) * 100.0,
        }
    }
}

pub struct MemoryMetrics {
    pub total_mb: f32,
    pub used_mb: f32,
    pub available_mb: f32,
    pub usage_percent: f32,
}
