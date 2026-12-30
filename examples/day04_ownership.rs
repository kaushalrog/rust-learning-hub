//! Day 04: Ownership, move semantics, and borrowing.

fn consume_len(s: String) -> usize {
    s.len()
}

fn borrow_len(s: &str) -> usize {
    s.len()
}

