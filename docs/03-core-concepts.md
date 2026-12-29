# Core Concepts: Ownership, Borrowing & Lifetimes

## Variables, Mutability & Shadowing

Bindings are immutable by default. Use `mut` for in-place mutation, or re-declare with `let` to **shadow** with a new value or type.

## Scalar & Compound Types

- Integers: `i8..i128`, `u8..u128`, `isize`, `usize`
- Floats: `f32`, `f64`
- `bool`, `char` (4-byte Unicode scalar value)
- Tuples `(i32, &str)` and fixed arrays `[u8; 4]`

## The Three Ownership Rules

1. Each value has a single owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value is dropped.

## Move vs Copy

Stack-only trivially copyable types (`i32`, `bool`, `f64`, `char`) implement `Copy`. Heap-owning types (`String`, `Vec<T>`) **move** by default; use `.clone()` only when an explicit deep copy is needed.

## Borrowing Rules

At any point in a scope, you may have **either**:
- Any number of immutable references (`&T`), **or**
- Exactly one mutable reference (`&mut T`).

References must always remain valid (no dangling pointers).

## Slices

Slices (`&str`, `&[T]`) are fat pointers `(ptr, len)` that borrow a contiguous view without allocating.

## Lifetimes

Lifetimes (`'a`) relate how long references remain valid relative to one another. They do **not** change how long data lives — they describe relationships for the compiler:

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```
