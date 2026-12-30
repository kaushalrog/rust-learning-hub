# Day 22: Threads & Channels

**Phase:** Week 4: Concurrency & Production
**Estimated time:** 60–90 minutes

## Focus

`std::thread`, `move`, `mpsc`, scoped threads (`thread::scope`).

## Hands-on Exercise

Split a word-counting job across N worker threads and merge results.

## Commands to Run

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Self-Check Question

- Why does `std::thread::scope` avoid `'static` bounds?

## Daily Checklist

- [ ] Read the linked guide section
- [ ] Complete the hands-on exercise
- [ ] Fix all compiler & clippy warnings
- [ ] Write a 2-line takeaway below

## Notes & Reflection

_Date:_
_Biggest win:_
_Confusing part to revisit:_
