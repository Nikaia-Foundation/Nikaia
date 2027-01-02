# ADR-once-field-v1: A record field computed once on first read, `Once[T]`

**Status:** Accepted
**Date:** 2026-12-19
**Answers:** How does a record keep a value computed on its first read and
hand it out by reference afterwards (Rust's `OnceLock<T>` with
`get_or_init`)? Met moving `Parsed` into Nikaia (Block move B0 (#4182)):
`Parsed::bounds_beside(&self) -> &BoundsBeside` is computed on first use.
**Supersedes / Related:**
* [ADR-mutability-v1](adr-mutability-v1.md): an item-level `let` (D10) answers a value
  for the whole program; this record answers a value per record.
* [ADR-351](adr-351.md) D8: no global state. `Once[T]` is a field, not a
  global, so D8 is not touched.
* Part I 6.2 (`Locked`): `Locked[T]` hands out `Seen[T]` inside a closure,
  because the value may change; a `Once[T]` never changes after it is set.

## 1. Question

`Locked[T]` cannot return a plain view of what it holds, since another task
may change it. A value that is set once and never changed again can be read
by plain view, but Nikaia has no type that says so. Without one, the record
computes the value eagerly (wasted work for most callers) or every caller
clones.

## 2. How others do it

Rust: `OnceLock<T>` / `OnceCell<T>`, `get_or_init(f) -> &T`. Swift: `lazy var`
(not thread-safe). Kotlin: `by lazy`. C#: `Lazy<T>`.

## 3. Options, weighed

* A `lazy` modifier on a field: new syntax for one case, and the initializer
  would need `self`, which a field declaration cannot see.
* A std type `Once[T]` (chosen): no syntax, the initializer is a closure at
  the read site, and it lowers to `std::sync::OnceLock<T>` one to one.

## 4. Decision

### D1 — `std.lock.Once[T]` holds a value set at most once

`Once[T]` is created empty with `Once.new()`. It is `Default`, `Send` and
`Sync` when `T` is.

### D2 — `get(ref self, init: fn() -> T) -> ref T`

The first call runs `init` and keeps its result; every call returns a view of
the kept value, tied to `self`. Two tasks calling at once run `init` once; the
other waits.

### D3 — `peek(ref self) -> ref T?`

Returns the value if it is set, without setting it.

### D4 — There is no way to change or clear the value

So a view of it stays valid as long as `self` does, and the checker treats it
like any field view.

### D5 — Lowered as `std::sync::OnceLock<T>`

`get` lowers to `get_or_init`, `peek` to `get`. Clone of a record holding a
`Once[T]` clones the value if set.

## 5. Consequences

`Parsed::bounds_beside` and similar caches move into Nikaia without clones.
Built by #4198.

## 6. What this does not decide

A `lazy` syntax, or a `Once` that can be reset.
