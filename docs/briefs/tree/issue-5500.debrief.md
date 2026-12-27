1. **Cost:** long check rounds. I ran full pre-push three times (about 8 minutes each, 1276 expectations) and `--both-settings` over six or seven filters three times. An extra build cycle came from the unproved check, which I ran only after the first full test round.
2. **Looked up:** the structure of `views.nika` (`walk_block`, `stores`, `descend`, `struct_handed_back`), ADR-views-v5 D8 and ADR-tether-v1 D27, and the visit helpers in `check_visit.nika`, `emit_walk.nika` and `buffers.nika` (`untethered_tails`).
3. **Checks:** `it`, `nikaia test` filters, clippy, unproved, pre-push and the `lower-std` fixpoint. Wasted: the first pre-push and test round (the code was rewritten afterwards), and two `it` runs whose summary my own `grep '^test result' | head -30` cut off, hiding two failures. A failed `sed` on a report also left the Rust test out of 6dddf0c5, so it needed its own commit.
4. **One change:** `builder.md` should put `unproved.nika -- --check` and the `it` module of the changed file right after the first `lower-std`/build, before any wide test run or pre-push.
5. **Issue:**
   - `wrong I5`: probe 2 already printed `2` at the lane's HEAD (56a079a87b).
   - `wrong I7`: the store is noted at the literal's own `let`, since the check of later uses knew only a `return` in the same block.
   - `rules-gap`: two Rust pins in `stored_views.rs` expected the refusal the issue calls wrong; no rule asks an issue to name existing tests that contradict it.
   - `knowledge: Lowering and lower-std | NK2302 for a local struct literal is decided in views.nika by views_a_local_struct, then whole_handed_back, which follows the name over the whole body.`
6. **Traps:**
   - Fact: Core | Filter `cargo test` with `^test result:` including the colon, since `^test result` also matches every `result_source::` test and a `head` then hides the failures.
   - Fact: Lowering and lower-std | A counter written `n += 1` in a compiler `.nika` adds an unproved overflow site; count with `.iter().filter(..).count()` or use `checked_add`.
   - Fact: Probes | Probe a struct field both as `Outer { p: out }` and as the shorthand `Outer { p }`, since NK2302's walk judged the two differently until 6dddf0c5.
7. **Next builder:**
   - Fact: Views and stores | Key files: `views.nika` (`whole_handed_back`, `descend_held`, `a_push_into_a_place`) and `crates/nikaia/tests/it/stored_views.rs`; run `cargo test --profile fast -p nikaia --test it -- stored_views:: result_source:: tethers::`.
   - Fact: Views and stores | A struct of views inside a tuple (`let pair = (out, 1)`, `return pair.0`) is still refused with NK2302 at f2c526ce, 2026-12-26.
   - Fact: Ledger and bounds proofs | `crates/nikaia-compiler/src` has 965 unproved index and 949 overflow sites at f2c526ce, 2026-12-26 (`unproved.nika -- --check`).
