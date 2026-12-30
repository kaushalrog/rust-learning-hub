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

## Self-Check Question

- How can lock ordering prevent deadlocks?

## Daily Checklist

- [ ] Read the linked guide section
- [ ] Complete the hands-on exercise
- [ ] Fix all compiler & clippy warnings
- [ ] Write a 2-line takeaway below

## Notes & Reflection

_Date:_
_Biggest win:_
_Confusing part to revisit:_
