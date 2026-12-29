# Collections, Closures & Iterators

## Vec<T> & String

`Vec<T>` is a growable contiguous buffer; `String` is a UTF-8 `Vec<u8>`. Pre-allocate with `with_capacity` when sizes are known.

## HashMap & BTreeMap

Use `HashMap` for O(1) average lookup and `BTreeMap` when sorted key iteration or range queries matter. Learn the `.entry(k).or_insert(...)` API.

## Closures: Fn, FnMut, FnOnce

- `Fn`: borrows environment immutably
- `FnMut`: borrows environment mutably
- `FnOnce`: consumes captured values (can be called once)

## Iterator Pipelines

Iterators are lazy until consumed by `.collect()`, `.sum()`, `.fold()`, or `for`:

```rust
let total: i32 = nums.iter().filter(|&&x| x % 2 == 0).map(|&x| x * 3).sum();
```

## Common Adapters

Master `.map()`, `.filter()`, `.filter_map()`, `.flat_map()`, `.enumerate()`, `.zip()`, `.windows()`, `.chunks()`, and `.fold()`.
