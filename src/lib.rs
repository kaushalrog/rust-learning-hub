//! Rust Learning Hub helper utilities used across examples and exercises.

/// Returns a greeting message for the given learner name.
pub fn greet(name: &str) -> String {
    format!("Welcome to Rust, {name}!")
}
