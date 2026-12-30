//! Day 08: Enums with payloads and exhaustive pattern matching.

#[derive(Debug)]
enum JobState {
    Queued,
    Running { percent: u8 },
    Done { output: String },
    Failed(String),
}

fn describe(state: &JobState) -> String {
    match state {
        JobState::Queued => "waiting in queue".into(),
        JobState::Running { percent } => format!("running ({percent}%)"),
        JobState::Done { output } => format!("finished: {output}"),
        JobState::Failed(err) => format!("failed: {err}"),
    }
}

fn main() {
    let states = [
        JobState::Queued,
        JobState::Running { percent: 65 },
        JobState::Done { output: "ok".into() },
        JobState::Failed("timeout".into()),
    ];
    for s in &states {
        println!("{}", describe(s));
    }
}
