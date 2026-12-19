1. **What cost the most:** one wasted build cycle, about 10 minutes. I wrote the host trait without `sync`, so it lowered to async (`impl Future`). I also didn't know a `throws` that also prints lowers to a generated union type. That took a second `lower-std` and build round.
2. **What I looked up that the brief could have handed me:**
   - How a Rust caller unpacks a Nikaia command's error (the `Manifests::error` pattern in `project.rs`, `__NikaiaThrows_X__io_IoError`, `Thrown::split`).
   - That `fs::read_to_string` and `fs::write` are async, so the command needs `block_on`.
   - That `migrate.rs` also calls `sources_under`.
   - The argument order of `fs::write` (path, root, data).
3. **Checks:**
   - Run: `nikaia check` on `fmt.nika`, two build cycles, a fixpoint check, the new test (once to record its output on the old Rust binary, once under `--both-settings`), `it fmt::`, `it migrate::`, `--lib fmt::`, 16 `tests/compiler` programs, clippy, pre-push.
   - Wasted: `it migrate::` and `--lib fmt::` ran 0 tests. `nikaia check` took over 2 minutes and left a stray `src/target/` behind.
4. **One change:** in the facts on host traits, say that a body-less host method needs `sync` when its Rust impl is synchronous, and point to `Manifests::error` as the way to map a union error.
5. **What the issue lacked:**
   - broke I9: item 1's test "prints `fmt_sources_under`'s list", but a `tests/compiler` program cannot call a nikaia-compiler function.
   - rules-gap: the issue did not name `migrate.rs`'s caller of `sources_under`. Its *Changes* list left that file out.
   - knowledge: Lowered types and host traits | A Nikaia `throws` fn that also prints throws the generated `__NikaiaThrows_<E>__io_IoError` union, which Rust matches by name, as `project.rs` `Manifests::error` does.
6. **Traps the next builder will meet:**
   - Fact: Lowered types and host traits | A host trait method without `sync` lowers to `impl Future`, so a synchronous Rust impl must have the method declared `sync` in Nikaia.
   - Fact: Core | `nikaia check crates/nikaia-compiler/src/F.nika` leaves an untracked `crates/nikaia-compiler/src/target/`; delete it before committing.
   - Fact: Tests and the gate | A command moved from Rust to Nikaia gets its test's expected output recorded with the old binary before the build, so that output is the reference.
7. **Next builder in this area:**
   - Fact: Moving Rust into Nikaia | `crates/nikaia/src/fmt.rs` now holds only `format`, its guard helpers (`placeless`, `renumbered_symbols`) and `Host`; the guard is the next move and needs a decision first (2026-12-19, 2a0637d8).
