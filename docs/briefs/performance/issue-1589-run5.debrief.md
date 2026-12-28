1. **What cost the most.** Most turns went into designing the D4 guard, before the context ran out. I had to learn how the NK1350 last-use machinery works (`a_clone_seen`, `reads_on_paths`, `choices_apart`, `clone_loans`). I also had to probe the NK1343 move-while-viewed defect, which pushed me to the conservative `lone_texts` pre-walk. The build took two cycles because the fixpoint re-lowered `check_numbers4.rs`; that is expected, not waste.
2. **What I looked up that the brief could have handed me:**
   - that the clone-last-use check lives in `check_takes.nika` (`a_clone_seen`, `needless_clones_said`);
   - that `on_node` in the emitter equals `id_of(receiver)` in the checker;
   - that the `rfind`/`replacen` branch in `emit_core_method_arm` runs before the in-place branch;
   - that `clone_owners` leaves out `s + "aa"`.
3. **Checks.** These were needed: two build/`lower-std` cycles, `nikaia test --both-settings --filter text_` (140 passed), clippy, fmt, `pre-push`, and lowering by hand to read the emitted Rust. These were wasted:
   - `cargo test -p nikaia-std --lib search:: index::`, run twice (the first filter was malformed), and there are no unit tests in those modules;
   - one turn looking for `main.nika.rs`, when `nikaia lower` writes `main.rs`.
4. **One change.** For an optimisation lane, the brief should name the existing analysis to reuse, e.g. "D4 last use = NK1350's `a_clone_seen` / `a_clone_read_after` in `check_takes.nika`". That saves the search through the checker.
5. **What the issue lacked:**
   - `knowledge: Lowering | a "last use" optimisation reuses NK1350's clone_owners/reads_on_paths machinery in check_takes.nika, and clone_owners admits only values clone_of_a_made_value accepts (not `a + b`)`.
   - `rules-gap: the issue did not name that a chain ending in replacen took search::replacen(&..) before the in-place branch (emit_core_method_arm), a ruled-in cause found only by lowering a probe`.
6. **Traps for the next builder:**
   - `Fact: Lowering | nikaia lower FILE writes FILE's stem + .rs (src/main.rs), not main.nika.rs.`
   - `Fact: Core | cargo test filters after --lib need a "--" before them and nikaia-std's search/index modules have no unit tests, so that check proves nothing.`
   - `Fact: Lowering | a "let x = s + t" binding is not in flow.clone_owners, so last-use optimisations keyed on it skip it; use an f-string or call in tests.`
