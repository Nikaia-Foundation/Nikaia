1. **Most time:** three full `lower-std`/build cycles (the first took over 20 minutes) plus one I killed to fix two `fmt` lines. The third was avoidable: I hadn't read the lowered Rust of a choice (`if`/`match`) passed to `contains_key` or bound by a `let` before building. I also lost 10 minutes to a forbidden `pgrep` wait loop.
2. **Looked up:** where a lookup key's form is decided (`a_key_read_as_it_is`, `a_lookup_key_lent`), the existing `a_text_bytes_view`, and who writes `lent_reads`. ADR-320 D11 (`s.bytes` is a view) was the governing rule, and the brief didn't name it.
3. **Checks:** a matrix of about 45 probes, both new tests on the old and new binary, seven test filters, clippy, pre-push and the lowering fixpoint. Wasted: five filter runs with a `--skip` that printed only a usage error, a clippy run whose verdict `head` cut off, and `nikaia-compiler --lib`, which has 0 tests.
4. **One change:** have `builder.md` say "before the first build, read the lowered Rust of every failing shape, choices and `let`s included", and correct its `--skip` advice for `nikaia test`.
5. **Issue:**
   - `wrong I7`: it suspected the emitter, but the checker decides the key's form.
   - `knowledge: Lowering and lower-std | A map key's form is chosen in the checker, by a_key_read_as_it_is for brackets and a_lookup_key_lent for methods; the emitter only writes it.`
6. **Traps:**
   - `Fact: Core | nikaia test --filter X --skip Y printed only a usage error on 2026-12-22 (run issue-3776), so check that a "test result" line appears.`
   - `Fact: Core | nikaia test rewrites the toolchain line of tests/compiler/nikaia.lock; write HEAD's copy back before committing.`
   - `Fact: Lowering and lower-std | A & on each arm of an if or match comes from the checker's lent_reads (lent_arms_view_and_new, lent_choice_of_places), not from the argument emitter.`
7. **Same area** (no topic section named):
   - `Fact: Lowering and lower-std | bytes_a_cut_of_a_mapping_keeps_the_file_mapped fails with NK1131 on 8a4282241a too (2026-12-22), so it is not from a995952f.`
