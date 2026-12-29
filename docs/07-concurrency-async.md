# Concurrency & Async Rust

## OS Threads & move Closures

Spawn OS threads with `std::thread::spawn` and transfer ownership using `move`.

## Message Passing with Channels

`std::sync::mpsc::channel()` encourages sharing state by communicating instead of locking.
