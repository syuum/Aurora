use chrono::Utc;

pub struct Tracer {
    events: Vec<TraceEvent>,
}

pub struct TraceEvent {
    pub timestamp: String,
    pub event_type: String,
    pub duration_us: u64,
    pub metadata: std::collections::HashMap<String, String>,
}

impl Tracer {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn add_event(&mut self, event_type: String, duration_us: u64) {
        self.events.push(TraceEvent {
            timestamp: Utc::now().to_rfc3339(),
            event_type,
            duration_us,
            metadata: std::collections::HashMap::new(),
        });
    }

    pub fn get_events(&self) -> &[TraceEvent] {
        &self.events
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }
}
