//! Day 12: Traits, default methods, and generic bounds.

trait Summary {
    fn title(&self) -> &str;
    fn summarize(&self) -> String {
        format!("Summary: {}", self.title())
    }
}

