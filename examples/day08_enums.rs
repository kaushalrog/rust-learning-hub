//! Day 08: Enums with payloads and exhaustive pattern matching.

#[derive(Debug)]
enum JobState {
    Queued,
    Running { percent: u8 },
    Done { output: String },
    Failed(String),
}

