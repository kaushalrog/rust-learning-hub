//! Day 12: Traits, default methods, and generic bounds.

trait Summary {
    fn title(&self) -> &str;
    fn summarize(&self) -> String {
        format!("Summary: {}", self.title())
    }
}

struct Article {
    headline: String,
    author: String,
}

impl Summary for Article {
    fn title(&self) -> &str {
        &self.headline
    }
    fn summarize(&self) -> String {
        format!("{} — by {}", self.headline, self.author)
    }
}

fn print_summary(item: &impl Summary) {
    println!("{}", item.summarize());
}

fn main() {
    let a = Article {
        headline: "Why Rust Eliminates Data Races".into(),
        author: "Study Notes".into(),
    };
    print_summary(&a);
}
