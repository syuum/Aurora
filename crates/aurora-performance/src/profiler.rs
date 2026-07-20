use std::time::{Instant, Duration};

pub struct Profiler {
    start_time: Option<Instant>,
    measurements: Vec<Measurement>,
}

struct Measurement {
    name: String,
    duration: Duration,
}

impl Profiler {
    pub fn new() -> Self {
        Self {
            start_time: None,
            measurements: Vec::new(),
        }
    }

    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
        self.measurements.clear();
    }

    pub fn stop(&mut self) -> crate::lib::ProfileResult {
        let duration = if let Some(start) = self.start_time {
            start.elapsed()
        } else {
            Duration::ZERO
        };

        crate::lib::ProfileResult {
            duration_ms: duration.as_secs_f64() * 1000.0,
            cpu_usage: Self::get_cpu_usage(),
            memory_mb: Self::get_memory_usage(),
        }
    }

    fn get_cpu_usage() -> f32 {
        // Would use sysinfo or similar
        50.0
    }

    fn get_memory_usage() -> f32 {
        // Would use sysinfo to get actual memory
        256.0
    }

    pub fn measure<F, T>(&mut self, name: &str, f: F) -> T
    where
        F: FnOnce() -> T,
    {
        let start = Instant::now();
        let result = f();
        let duration = start.elapsed();

        self.measurements.push(Measurement {
            name: name.to_string(),
            duration,
        });

        result
    }
}
