//! Day 04: Ownership, move semantics, and borrowing.

fn consume_len(s: String) -> usize {
    s.len()
}

fn borrow_len(s: &str) -> usize {
    s.len()
}

fn main() {
    let owned = String::from("ownership");
    println!("borrowed len = {}", borrow_len(&owned));
    println!("still usable: {owned}");
    println!("consumed len = {}", consume_len(owned));
}
