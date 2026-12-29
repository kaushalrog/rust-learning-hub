# Testing, Tooling & Performance

## Unit, Integration & Doc Tests

Unit tests live in `#[cfg(test)] mod tests`, integration tests in `tests/*.rs`, and doc tests run directly inside `///` code blocks.

## Linting & Formatting

Run `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` in CI.

## Benchmarking & Profiling

Use `criterion` for microbenchmarks, `cargo flamegraph` for CPU hotspots, and `std::hint::black_box` to avoid dead-code elimination.

## Memory & UB Checking

Run `cargo +nightly miri test` on unsafe code to catch undefined behavior and aliasing violations.

## Performance Rules of Thumb

1. Measure before optimizing.
2. Avoid needless `.clone()` and `format!` in hot loops.
3. Prefer contiguous slices over pointer-chasing.
4. Reuse buffers and pre-allocate capacities.
