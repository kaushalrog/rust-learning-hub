//! Rust Learning Hub helper utilities used across examples and exercises.

/// Returns a greeting message for the given learner name.
pub fn greet(name: &str) -> String {
    format!("Welcome to Rust, {name}!")
}

/// Checks whether a slice is sorted in non-decreasing order.
pub fn is_sorted_slice<T: Ord>(items: &[T]) -> bool {
    items.windows(2).all(|w| w[0] <= w[1])
}
