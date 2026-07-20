use thiserror::Error;

#[derive(Error, Debug)]
pub enum PerfError {
    #[error("Profiling error: {0}")]
    ProfilingError(String),

    #[error("Benchmark error: {0}")]
    BenchmarkError(String),

    #[error("Metrics collection error: {0}")]
    MetricsError(String),
}

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
