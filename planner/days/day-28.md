# Day 28: Unsafe & FFI Overview

**Phase:** Week 4: Concurrency & Production
**Estimated time:** 60–90 minutes

## Focus

Raw pointers, safety invariants, C ABI basics, `miri`.

## Hands-on Exercise

Read a safe wrapper implementation and document its `// SAFETY:` proofs.

## Commands to Run

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Self-Check Question

- What are the 5 operations allowed inside `unsafe`?

## Daily Checklist

- [ ] Read the linked guide section
- [ ] Complete the hands-on exercise
- [ ] Fix all compiler & clippy warnings
- [ ] Write a 2-line takeaway below

## Notes & Reflection

_Date:_
_Biggest win:_
_Confusing part to revisit:_
