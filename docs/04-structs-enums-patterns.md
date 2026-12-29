# Structs, Enums & Pattern Matching

## Structs & impl Blocks

Group data with `struct` and behavior with `impl`. Prefer associated constructors (`new`), `&self` readers, and `&mut self` mutators.

## Enums (Algebraic Data Types)

Rust enums can hold different payloads per variant, letting you **make invalid states unrepresentable**:

```rust
enum Event {
    Connected { id: u64 },
    Message(String),
    Closed,
}
```

## Option<T> Instead of Null

Rust has no `null`. Use `Option<T>` (`Some(T)` / `None`) with combinators like `.map()`, `.and_then()`, `.unwrap_or_default()`, and `?`.

## Exhaustive match

`match` forces every possible variant to be handled, preventing forgotten edge cases during refactors.

## if let, while let & let else

Use `if let` when matching one variant, `while let` for loops over `Option`, and `let ... else` for concise early returns.
