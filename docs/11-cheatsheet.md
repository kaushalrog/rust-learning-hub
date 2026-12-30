# Rust Quick-Reference Cheatsheet

## String vs &str

- Use `&str` in function parameters when you only read text.
- Use `String` when a struct needs to own text or you build text dynamically.

## Option & Result Idioms

- `opt.unwrap_or_else(|| default())`
- `res.map_err(MyErr::from)?`
- `opt.ok_or(MyErr::Missing)?`
- `let Some(x) = opt else { return; };`

## Borrow Checker Fixes

- Clone *only* when ownership must diverge.
- Shorten borrow scopes with inner blocks `{ ... }`.
- Return owned values instead of references to locals.
- Split large structs into smaller borrowed fields.

## Essential Derives

`#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]`
