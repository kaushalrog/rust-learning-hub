# Concurrency & Async Rust

## OS Threads & move Closures

Spawn OS threads with `std::thread::spawn` and transfer ownership using `move`.

## Message Passing with Channels

`std::sync::mpsc::channel()` encourages sharing state by communicating instead of locking.

## Shared State: Arc<Mutex<T>>

Combine atomic reference counting (`Arc`) with mutual exclusion (`Mutex` or `RwLock`) for safe multi-threaded mutation.

## Send & Sync

- `Send`: safe to move across thread boundaries.
- `Sync`: safe to share `&T` across threads concurrently.

## async/await & Tokio

Async tasks multiplex thousands of I/O-bound operations on a few OS threads. `#[tokio::main]` sets up the executor; use `tokio::select!`, `tokio::spawn`, and bounded `mpsc` channels for backpressure.

## Avoiding Common Pitfalls

Never hold a `std::sync::MutexGuard` across an `.await`, and offload CPU-heavy work via `tokio::task::spawn_blocking` or `rayon`.
