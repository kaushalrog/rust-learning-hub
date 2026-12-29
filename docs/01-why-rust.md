# Why Rust?

## The Core Promise

Rust delivers **memory safety, thread safety, and C/C++-class performance** without a garbage collector or runtime VM. The compiler enforces ownership and aliasing rules at compile time so entire classes of bugs vanish before deployment.

## Memory Safety Without a Garbage Collector

Languages historically forced a choice:

- **Manual memory (C/C++):** Fast and predictable, but prone to use-after-free, double-free, buffer overflows, and dangling pointers.
- **Garbage-collected (Java, Go, Python, JS):** Safe memory management, but unpredictable GC pauses and higher memory overhead.

Rust uses **ownership + borrowing + RAII** checked at compile time: zero GC pauses, deterministic `Drop`, minimal memory footprint.

## Zero-Cost Abstractions

Iterators, closures, generics, and `async`/`await` compile down to tight machine code (monomorphization + inlining) that matches hand-written loops.

## Fearless Concurrency

`Send` and `Sync` marker traits plus the borrow checker turn data races into **compile errors** instead of rare production heisenbugs.

## Rust vs Other Languages

| Feature | Rust | C++ | Go | Python |
|---|---|---|---|---|
| Memory Safety | Compile-time | Manual | GC | GC |
| Runtime Overhead | Minimal | Minimal | Small GC | High VM |
| Concurrency Safety | Compile-time | Manual | Runtime/Race detector | GIL / async |
| Binary Size | Small | Small | Medium | Interpreter |
| Learning Curve | Steep upfront | Very steep | Gentle | Gentle |

## When to Use Rust

- High-throughput APIs, proxies, and microservices
- CLIs and developer tooling (e.g., `ripgrep`, `fd`, `uv`, `ruff`)
- Databases, storage engines, and distributed systems
- Embedded firmware and OS components
- WebAssembly modules and native extensions for Python/Node.js

## When NOT to Use Rust

- Quick throwaway scripts where Python/bash is faster to write
- Rapid CRUD prototypes where team velocity beats latency
- Data science/ML notebooks where Python ecosystems dominate
- Projects where the team lacks time to climb the initial borrow-checker curve
