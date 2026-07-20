use std::time::Instant;

pub struct Benchmarker;

impl Benchmarker {
    pub async fn run_benchmark<F>(name: &str, iterations: u32, f: F) -> BenchmarkResult
    where
        F: Fn() + Send + 'static,
    {
        let start = Instant::now();
        
        for _ in 0..iterations {
            f();
        }
        
        let total_time = start.elapsed();
        let avg_time = total_time.as_secs_f64() / iterations as f64;

        BenchmarkResult {
            name: name.to_string(),
            iterations,
            total_time_ms: total_time.as_secs_f64() * 1000.0,
            avg_time_us: avg_time * 1_000_000.0,
        }
    }
}

pub struct BenchmarkResult {
    pub name: String,
    pub iterations: u32,
    pub total_time_ms: f64,
    pub avg_time_us: f64,
}

impl std::fmt::Display for BenchmarkResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {:.2}ms total, {:.2}µs avg ({} iterations)",
            self.name, self.total_time_ms, self.avg_time_us, self.iterations
        )
    }
}
