use crate::{Profiler, MetricsCollector};
use aurora_core::error::Result;

pub struct ReportGenerator;

impl ReportGenerator {
    pub fn generate(profiler: &Profiler, metrics: &MetricsCollector) -> Result<String> {
        let cpu = metrics.get_cpu_usage();
        let mem = metrics.get_memory_usage();

        let report = format!(
            r#"
╔════════════════════════════════════════╗
║     Aurora Performance Report          ║
╠════════════════════════════════════════╣
║ CPU Usage:          {:.1}%              ║
║ Memory (Total):     {:.1}MB             ║
║ Memory (Used):      {:.1}MB             ║
║ Memory (Available): {:.1}MB             ║
║ Memory Usage:       {:.1}%              ║
╚════════════════════════════════════════╝
            "#,
            cpu,
            mem.total_mb,
            mem.used_mb,
            mem.available_mb,
            mem.usage_percent
        );

        Ok(report)
    }
}
