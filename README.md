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
