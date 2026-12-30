# Rust Glossary

Quick definitions of terms you'll encounter often.

- **Crate:** The smallest compilation unit in Rust (binary or library).

- **Borrow Checker:** Compiler pass that verifies references follow aliasing and lifetime rules.

- **Monomorphization:** Generating specialized machine code for each concrete generic type.

- **Trait:** An interface defining shared behavior across types.

- **Lifetime:** A compile-time label describing how long a reference stays valid.

- **Slice:** A fat pointer (`ptr`, `len`) borrowing a contiguous sequence of elements.

- **RAII:** Resource Acquisition Is Initialization — resources are freed automatically via `Drop`.

- **Zero-Cost Abstraction:** High-level syntax that compiles to code as fast as hand-written low-level code.

- **Interior Mutability:** Mutating data behind an immutable reference using `Cell`/`RefCell`/`Mutex`.

- **Fat Pointer:** A two-word pointer containing a data address plus metadata (length or vtable).

- **Orphan Rule:** You can implement a trait for a type only if either the trait or type is local to your crate.

- **Edition:** Opt-in language evolution epoch (`2015`, `2018`, `2021`, `2024`) with full cross-edition compat.
