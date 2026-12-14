1. **What cost the most time.** Three build cycles. The first stopped on a third caller of `emit_stream_each` in `emit_core_leaves.nika` that my grep had missed. The second build was needed because rustc wants the lifetimes named in an `impl` header (`impl From<&Item>` fails, it must be `Item<'_, …>`). I also spent turns finding out that `Yaml::events_reader` does not exist.
2. **What I had to look up that the brief could have given me:**
   - `events` takes a value, so no reader is written for it (`emit_stream_readers`).
   - `Event` is owned because yaml's own code calls `.clone()`.
   - `de.rs` reads `native::events(&docs)`, not the `@stream` call.
   - The fixture layout of `a_rust_library_reads_a_stream_entry`.
3. **Checks.** Useful:
   - the new test, plus a run on `$NIKAIA_OLD` that fails;
   - the stream and reader tests;
   - the facade built and run by hand;
   - clippy, fmt and pre-push.

   Wasted:
   - packages/yaml's `facade` test, red on `develop` because of its harness;
   - the yaml experiment that removes the clones, which belongs to #2417.
4. **One change.** Before writing code, the builder should run `where.nika` on a function whose signature it is about to change. That would have saved the first cycle.
5. **What the issue lacked:**
   - `wrong I7`: it names `Yaml::events_reader` and the reader rule as what forces `Event` owned. Neither holds: there is no reader, and the clones in yaml's code do it.
   - `broke I5`: it gives no probe showing which consumer actually forces `Event` owned.
   - `knowledge: Checker and views | str::as_str is unstable on rustc 1.97, so Rust code that must accept both a String field and its &str form reads it through AsRef<str>.`
6. **Traps for the next builder:**
   - Fact: Checker and views | An `impl` header over a borrowing Nikaia type must name each lifetime (`Item<'_, '_>`, one per view field by `emit_item_slots`), while a fn parameter `&Item` may leave them out.
   - Fact: Checker and views | A Nikaia helper that builds a struct from a text parameter it keeps is NK2302; build a viewing value inside the grammar action itself.
   - Fact: Core | A test program cannot be run with `nikaia run FILE` inside a project; use `nikaia test --project tests/compiler --filter NAME`.
   - Fact: Core | packages/yaml's `facade` test is red on `develop` (its harness stops at "the name leaves the root it was given: scripts/gate.nika"); check the facade by copying the package, running `nikaia build`, then `cargo run` in `tests/facade`.
7. **For the next builder in this area:**
   - Fact: Grammar streams | The Rust reader and its owned twin are written by `emit_stream_reader`, `emit_stream_owned_form` and `emit_owned_part` in `emit_grammar.nika`; the fixture is `tests/compiler/rust_library_stream_views` (2026-11-22, 281f8dad).
   - Fact: Grammar streams | A hand build with `CARGO_TARGET_DIR` set to the cache entry root writes `debug/` there, 2.7 GB for yaml-facade (2026-11-22, 281f8dad); point it at a key subdirectory or delete it afterwards.
