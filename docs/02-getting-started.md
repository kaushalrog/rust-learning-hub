# Getting Started & Tooling

## Installing with rustup

`rustup` manages Rust toolchains (`stable`, `beta`, `nightly`) and cross-compilation targets.

```bash
rustup update stable
rustup component add clippy rustfmt rust-analyzer
```

## Cargo Essentials

| Command | Purpose |
|---|---|
| `cargo new app` | Create binary crate |
| `cargo new --lib lib` | Create library crate |
| `cargo check` | Fast type & borrow check without linking |
| `cargo build --release` | Optimized production binary |
| `cargo test` | Run unit, integration, and doc tests |
| `cargo clippy` | Lint for idiomatic Rust |
| `cargo fmt` | Auto-format with `rustfmt` |
| `cargo doc --open` | Build and open local API docs |

## Project Layout

Standard layout separates library logic (`src/lib.rs`) from thin binary entry points (`src/main.rs`), integration tests (`tests/`), benchmarks (`benches/`), and runnable demos (`examples/`).

## Cargo Workspaces

A workspace lets multiple crates share a single `Cargo.lock` and `target/` directory:

```toml
[workspace]
members = ["crates/core", "crates/cli", "crates/server"]
resolver = "2"
```

## Release Profiles

Tune release builds in `Cargo.toml`:

```toml
[profile.release]
lto = "thin"
codegen-units = 1
strip = true
```
