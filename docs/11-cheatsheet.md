# Rust Quick-Reference Cheatsheet

## String vs &str

- Use `&str` in function parameters when you only read text.
- Use `String` when a struct needs to own text or you build text dynamically.
