pub struct Inspector;

impl Inspector {
    pub fn display_stats(stats: &crate::lib::ProfileResult) {
        println!("\n=== Performance Report ===");
        println!("Duration: {:.2}ms", stats.duration_ms);
        println!("CPU Usage: {:.1}%", stats.cpu_usage);
        println!("Memory: {:.1}MB", stats.memory_mb);
        println!("=========================\n");
    }

    pub fn export_json(stats: &crate::lib::ProfileResult) -> String {
        serde_json::json!({
            "duration_ms": stats.duration_ms,
            "cpu_usage": stats.cpu_usage,
            "memory_mb": stats.memory_mb,
        })
        .to_string()
    }
}
