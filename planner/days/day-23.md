# Day 23: Shared State & Sync

**Phase:** Week 4: Concurrency & Production
**Estimated time:** 60–90 minutes

## Focus

`Arc<Mutex<T>>`, `RwLock`, atomics, `Send`/`Sync`, deadlock avoidance.

## Hands-on Exercise

Build a thread-safe hit counter and LRU-lite cache.

## Commands to Run

```bash
cargo check
cargo test
cargo clippy --all-targets
```
