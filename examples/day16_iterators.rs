//! Day 16: Zero-cost iterator pipelines and custom Iterator.

struct Fibonacci {
    curr: u64,
    next: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Self { curr: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<Self::Item> {
        let value = self.curr;
        self.curr = self.next;
        self.next = value.checked_add(self.next)?;
        Some(value)
    }
}

