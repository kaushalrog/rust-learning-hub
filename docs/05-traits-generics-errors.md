# Traits, Generics & Error Handling

## Generics & Monomorphization

Generic functions and types are specialized at compile time, giving zero runtime dispatch cost at the trade-off of slightly larger binaries.

## Traits & Trait Bounds

Traits define shared behavior. Bound generics with `T: Display + Clone` or `where` clauses for readability.

## Static vs Dynamic Dispatch

- **Static (`impl Trait` / `<T: Trait>`):** Inlined, fastest, homogeneous collections.
- **Dynamic (`Box<dyn Trait>` / `&dyn Trait`):** Vtable lookup, heterogeneous collections, smaller code size.

## Result<T, E> and the ? Operator

Propagate recoverable errors cleanly with `?`, converting error types automatically via `From`.

## thiserror vs anyhow

- Use **`thiserror`** in libraries to expose structured, matchable error enums.
- Use **`anyhow`** in applications/CLIs for ergonomic context chains (`.context("loading config")?`).

## Panic Discipline

Reserve `panic!`, `.unwrap()`, and `.expect()` for unrecoverable invariants and tests — never for untrusted user input or network errors.
