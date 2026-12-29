# Rust Learning Hub — Complete Guide & 30-Day Planner

A complete, private self-study repository covering **why Rust exists**, **core language mechanics**, **production patterns**, **runnable examples**, **capstone projects**, and a **structured 30-day planner**.

## Why This Repo?

- Understand *why* teams choose Rust over C++, Go, Python, and Node.js
- Master ownership, borrowing, lifetimes, traits, errors, and concurrency
- Follow a realistic **30-day study plan** (60–90 minutes/day)
- Build 5 practical capstone projects
- Keep a quick-reference cheatsheet handy

## Repository Structure

```text
.
├── README.md
├── Cargo.toml
├── src/
│   └── lib.rs
├── docs/                # Deep-dive guides (Why Rust -> Production)
├── planner/
│   ├── 30-day-planner.md
│   └── days/            # Day 01 to Day 30 lesson sheets
├── examples/            # Small, focused Rust source files
├── projects/            # 5 guided capstone project specs
└── quizzes/             # Topic-by-topic self-check questions
```

## Quick Start

```bash
# Install Rust via rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Verify toolchain
rustc --version && cargo --version

# Run library tests
cargo test

# Run a specific example
cargo run --example day01_hello
```

## Reading Guide

1. Start with [docs/01-why-rust.md](docs/01-why-rust.md) to build intuition for Rust's trade-offs.
2. Follow [planner/30-day-planner.md](planner/30-day-planner.md) day by day.
3. Keep [docs/11-cheatsheet.md](docs/11-cheatsheet.md) open while coding.
4. Pick at least one project from [projects/](projects/) after Day 15 and one after Day 25.
