pub mod profiler;
pub mod benchmarker;
pub mod metrics;
pub mod tracer;
pub mod inspector;
pub mod report;
pub mod error;

pub use profiler::Profiler;
pub use benchmarker::Benchmarker;
pub use metrics::MetricsCollector;
pub use tracer::Tracer;
pub use inspector::Inspector;
pub use report::ReportGenerator;
pub use error::{PerfError, Result};

use aurora_core::error::Result as CoreResult;

/// パフォーマンス管理システム
pub struct PerformanceManager {
    profiler: Profiler,
    metrics: MetricsCollector,
    tracer: Tracer,
}

impl PerformanceManager {
    pub fn new() -> CoreResult<Self> {
        Ok(Self {
            profiler: Profiler::new(),
            metrics: MetricsCollector::new(),
            tracer: Tracer::new(),
        })
    }

    pub fn start_profiling(&mut self) {
        self.profiler.start();
    }

    pub fn stop_profiling(&mut self) -> ProfileResult {
        self.profiler.stop()
    }

    pub fn collect_metrics(&mut self) -> CoreResult<()> {
        self.metrics.collect();
        Ok(())
    }

    pub fn get_report(&self) -> CoreResult<String> {
        ReportGenerator::generate(&self.profiler, &self.metrics)
    }
}

#[derive(Debug, Clone)]
pub struct ProfileResult {
    pub duration_ms: f64,
    pub cpu_usage: f32,
    pub memory_mb: f32,
}
