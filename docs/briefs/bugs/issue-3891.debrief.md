1. **Cost:** three full build and `lower-std` cycles with probe or test runs, about 6 to 10 minutes or more each. The third came from my view-slot rule being too broad: it read the literal-only text tier as a written view, which only the Rust `it` test in `keeps.rs` caught, after the seven `tests/compiler` groups were done.
2. **Looked up:** D32's text, how `keeps.nika` feeds `buffers.nika` (kept or lent, then the frame's keep), where `contract.stores` is filled (`views.nika`, `places_of`), and the meaning of `Type.lasting`.
3. **Checks:** four probe sets on the old and new binaries, seven `tests/compiler` filters, `it` (406 tests), clippy, pre-push and the fixpoint. Wasted: the first round of filters (run again after the rule changed), `--lib keeps:: buffers::` (0 tests), and the first probe matrix (`HashMap` without its module).
4. **One change:** `builder.md` should say that a change to `keeps.nika`, `buffers.nika` or `views.nika` runs `cargo test -p nikaia --test it -- keep tether buffer views ledger lent` right after the first build, before the `tests/compiler` filters.
5. **Issue lacked:**
   - `wrong I7`: the suspected unrelated lifetimes were false; `fill` took `a` by value because `keeps.nika` counted it as kept.
   - `knowledge: Lowering and lower-std | A parameter lowered by value where a view of it is stored means keeps.nika counted it as kept, not a lifetime fault.`
6. **Traps:**
   - Fact: Lowering and lower-std | `Ty` drops `Type.lasting`, so a `Vec[String]` filled only with literals looks like a list of views in `keeps.nika`; ask the declared `Type`.
   - Fact: Lowering and lower-std | `nikaia fmt` on `buffers.nika` rewrites about 20 old hunks (#4100); apply your edits without it.
   - Fact: Core | `cargo test -p nikaia-compiler --lib keeps::` and `buffers::` run 0 tests; their Rust tests are in `crates/nikaia/tests/it/`, such as `keeps.rs`.
7. **Same area next:**
   - Fact: Views and keeps | Start at `keep_method_arguments` in `keeps.nika` (kept or lent), `stored_arguments` and `flow_into_kept` in `buffers.nika` (what a call stores goes into the frame's keep), and `places_of` in `views.nika` (`contract.stores`).
   - Fact: Views and keeps | `nikaia lower F.nika` shows the choice at once: `a: Arm` is kept, `a: &'a Arm` is lent, `__keep_frame.put(..)` is held by the frame.
   - Fact: Views and keeps | An owner put in the frame's keep still cannot be moved or changed after the view's last use (NK1343; probes in #3891's report, 2026-12-24, 8d077738).
