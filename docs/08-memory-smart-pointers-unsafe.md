# Smart Pointers, Memory & Unsafe

## Box<T>

Heap allocation with single ownership; useful for recursive types and trait objects.

## Rc<T> vs Arc<T>

`Rc<T>` is single-threaded reference counting; `Arc<T>` is atomic and thread-safe. Pair with `Weak<T>` to break cycles.

## Cell<T> & RefCell<T>

Interior mutability checked at runtime (`RefCell`) or copy-based (`Cell`) for single-threaded graphs and caches.

## Cow<'a, T>

Clone-on-Write avoids allocating when borrowing suffices, cloning only on mutation.

## Unsafe Rust

`unsafe` unlocks 5 superpowers (raw pointers, calling unsafe fns/FFI, mutable statics, unsafe traits, unions). Always wrap `unsafe` in a minimal safe API with `// SAFETY:` comments.
