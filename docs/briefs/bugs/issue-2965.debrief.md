1. **What cost the most:** writing the map probe, which took three tries. `Map` doesn't exist, `use collections::HashMap` is NK1337, and a bare `HashMap` is NK1135; it needs `use std::collections` plus `collections::HashMap`. The second cost was finding the Rust type `Shared` lowers to: grepping `struct Shared` found only a private type in `channel.rs`. Lowering the probe and reading `p.rs` showed `Rc` at once.
2. **What I looked up:** how `Shared` lowers (`Rc`, or `Arc` when a task crosses with it; chosen in `emit_keeps.nika`), where `Get` lives (`crates/nikaia-std/src/index.rs`) and how std tests import a map.
3. **Checks:**
   - Useful: the five-shape probe matrix on the old binary, the fails-before run with HEAD's `index.rs`, the test in both settings, fmt, clippy and pre-push.
   - Wasted: `cargo test -p nikaia-std --lib index::`, which has 0 tests.
   - Likely not needed: the compiler build. The probes picked up the edited std runtime without a rebuild.
4. **One change that would have saved the most:** a Core line saying "an NK1343 on a std trait bound is read from `nikaia lower F.nika` first", which shows the Rust type and the call the emitter wrote.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, the index read in `emit_core_reads.nika`, was wrong. The emitter writes `get(&s, 1)` on purpose; std's `Get` had no impl for `Rc`/`Arc`.
   - `knowledge: Probes | A map in a probe is written use std::collections and collections::HashMap[K, V] = collections::HashMap(); Map does not exist.`
6. Fact: Probes | A `Shared[T]` lowers to `std::rc::Rc<T>`, or `std::sync::Arc<T>` when a task crosses with it, so a std trait the emitter calls on it (like `Get`) needs an impl for both handles.

   Fact: Core | A change to a `crates/nikaia-std/src/*.rs` runtime file reaches `nikaia run` and `nikaia test` programs without rebuilding the compiler, so a fails-before run needs only HEAD's file put back.
7. Fact: none
