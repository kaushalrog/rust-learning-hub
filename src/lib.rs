//! Rust Learning Hub helper utilities used across examples and exercises.

/// Returns a greeting message for the given learner name.
pub fn greet(name: &str) -> String {
    format!("Welcome to Rust, {name}!")
}

/// Checks whether a slice is sorted in non-decreasing order.
pub fn is_sorted_slice<T: Ord>(items: &[T]) -> bool {
    items.windows(2).all(|w| w[0] <= w[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        assert_eq!(greet("Kaushal"), "Welcome to Rust, Kaushal!");
    }

    #[test]
    fn test_is_sorted_slice() {
        assert!(is_sorted_slice(&[1, 2, 2, 5]));
        assert!(!is_sorted_slice(&[3, 1, 2]));
    }
}
