1. **Most turns:** rebuilding the probe. `db::raw` no longer throws and `db::NotIdentifier` doesn't exist, so I needed three scratch-package tries before I hit the boxed shape (the set has to hold `?`, here from a trait method). Two more test runs went to my own slips: `f"SELECT {name}"` always has a space, and a loop element over a literal list is a view.
2. **Looked up:** when a catch's error arrives boxed (a set holding `?`); that `name_of_error` already knew dependency errors through `own_contracts.types`; and the existing two-package test pattern (`dependency_error_beside_io_error_in_a_sum.nika`).
3. **Checks:**
   - Useful: the probes on old and new binaries, one cycle plus the fixpoint, `--filter catch/sum/dependency_error`, clippy, fmt, pre-push.
   - Wasted: running `cargo build` by hand in the generated `target/nikaia/build` (it read stale sources), and the first two test runs (my test-input mistakes).
4. **Change that would save most:** have the driver re-run a `Found:`'s probe on HEAD when it files the issue, and mark it stale when a name in it no longer exists.
5. **What the issue lacked:**
   - `broke I5`: the probe was not copied whole (no lib file, no manifest), and it names APIs that no longer exist.
   - `broke I7`: the suspected cause came with no settling check.
   - `knowledge: Probes | a dependency's error reaches a catch boxed only when the callee's set holds "?", e.g. from a generic trait method that throws; one named error stays typed and works.`
6. **Facts:**
   - Fact: Probes | A two-package probe is a scratch `lib/` and `app/` with `[dependencies] lib = { path = "..." }`, run by `nikaia run src/main.nika` in `app/`; the generated Rust is in `app/target/nikaia/gen/<pkg>/<pkg>.rs`.
   - Fact: Probes | In a test, an element of `for name in ["a", "b"]` is a view, so passing it to an owned `String` parameter is NK1102; pass `f"{name}"`.
7. **Facts (work area):**
   - Fact: Lowering and lower-std | `member_of` (`emit_items.nika`) decides which error sum member a `match error` arm belongs to; since e7c10884 (2026-11-30) it asks `error_kind_known`, which also knows a dependency's error types, the same rule as `name_of_error`.
   - Fact: Lowering and lower-std | A dependency's `pub fn` throwing two or more named errors returns its private `crate::__NikaiaThrows_…` enum, which the caller renames as its own; every call fails as NK1343 (HEAD d0cbd0eab plus e7c10884, 2026-11-30, no decision yet).
