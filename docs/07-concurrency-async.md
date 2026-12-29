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
