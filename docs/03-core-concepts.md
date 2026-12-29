# Core Concepts: Ownership, Borrowing & Lifetimes

## Variables, Mutability & Shadowing

Bindings are immutable by default. Use `mut` for in-place mutation, or re-declare with `let` to **shadow** with a new value or type.

## Scalar & Compound Types

- Integers: `i8..i128`, `u8..u128`, `isize`, `usize`
- Floats: `f32`, `f64`
- `bool`, `char` (4-byte Unicode scalar value)
- Tuples `(i32, &str)` and fixed arrays `[u8; 4]`
