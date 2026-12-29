# Traits, Generics & Error Handling

## Generics & Monomorphization

Generic functions and types are specialized at compile time, giving zero runtime dispatch cost at the trade-off of slightly larger binaries.

## Traits & Trait Bounds

Traits define shared behavior. Bound generics with `T: Display + Clone` or `where` clauses for readability.
