//! Day 21: Fearless concurrency with Arc<Mutex<T>> and scoped threads.

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let total = Arc::new(Mutex::new(0usize));
    let chunks = [1..=25usize, 26..=50, 51..=75, 76..=100];

    thread::scope(|s| {
        for range in chunks {
            let total = Arc::clone(&total);
            s.spawn(move || {
                let partial: usize = range.sum();
                *total.lock().expect("mutex poisoned") += partial;
            });
        }
    });

    println!("sum 1..=100 = {}", *total.lock().expect("mutex poisoned"));
}
