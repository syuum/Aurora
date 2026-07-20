use std::collections::HashMap;
use std::time::{Instant, Duration};

pub struct GpuProfiler {
    scopes: HashMap<String, ScopeData>,
    current_scope: Option<ProfileScope>,
}

struct ScopeData {
    total_duration: Duration,
    call_count: u64,
}

pub struct ProfileScope {
    name: String,
    start: Instant,
}

impl GpuProfiler {
    pub fn new() -> Self {
        Self {
            scopes: HashMap::new(),
            current_scope: None,
        }
    }

    pub fn scope(&mut self, name: &str) -> ProfileGuard<'_> {
        self.current_scope = Some(ProfileScope {
            name: name.to_string(),
            start: Instant::now(),
        });
        ProfileGuard { profiler: self }
    }

    // crate::lib::GpuStats から crate::GpuStats に修正
    pub fn get_stats(&self) -> crate::GpuStats {
        let total_time: Duration = self.scopes.values().map(|s| s.total_duration).sum();
        let call_count: u64 = self.scopes.values().map(|s| s.call_count).sum();

        // crate::lib::GpuStats から crate::GpuStats に修正
        crate::GpuStats {
            fps: if total_time.as_secs_f32() > 0.0 {
                call_count as f32 / total_time.as_secs_f32()
            } else {
                0.0
            },
            gpu_time_ms: total_time.as_secs_f32() * 1000.0,
            memory_used: 0,
        }
    }
}

pub struct ProfileGuard<'a> {
    profiler: &'a mut GpuProfiler,
}

impl<'a> Drop for ProfileGuard<'a> {
    fn drop(&mut self) {
        if let Some(scope) = self.profiler.current_scope.take() {
            let duration = scope.start.elapsed();
            let entry = self.profiler.scopes.entry(scope.name).or_insert(ScopeData {
                total_duration: Duration::ZERO,
                call_count: 0,
            });
            entry.total_duration += duration;
            entry.call_count += 1;
        }
    }
}