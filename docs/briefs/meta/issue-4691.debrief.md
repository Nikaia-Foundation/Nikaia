1. **Most cost:** the regression in `an_option_defaults_to_a_dependencys_struct` (a second fix round, two more full cycles), the second cause (field copies skipped for `lib::User`), and one test/pre-push/dry-run chain that passed the 10-minute foreground limit.
2. **Looked up:** how the build-time program is emitted (`comptime_lowered_units`, `emit_unit` in `comptime_run.rs`), where a dependency's traits are imported (`emit_item_package_traits`), and when NK1111 fires (already in the lookup file, read too late).
3. **Checks:** `lower-std` with fixpoint, build, 11 `--both-settings` filters, `it` comptime+attributes, both tests on the old binary, fmt, clippy, pre-push, commit dry run. Wasted: one whole cycle on a binary that was not rebuilt, because my script went on after `lower-std` refused; one clippy run whose verdict `head` cut off; two pre-push runs red on NK1111.
4. **One change:** builder.md's cycle should stop at the first `lower-std` refusal instead of going on to the build and tests.
5. **The issue:**
   - `wrong I7`: it suspected the library struct is lowered differently; the emitter's ledger lacked the dependency's entries.
   - `rules-gap`: its probe did not cover walking a dependency's own struct, which had a separate cause.
   - `knowledge: Lowering | A build-time run keeps only the items its value reaches, but its packages' ledgers are derived before that trimming.`
6. **Traps:**
   - Fact: Core | Stop a cycle script when the first `lower-std` prints a refusal, or the tests after it run on the old binary.
   - Fact: Core | A plain string holding a child program draws NK1111 for a body of one call such as `{ println(V) }`, also spread over lines; a second statement in the body silenced it.
7. **Build-time programs (new topic):**
   - Fact: Build-time programs | Key files: `comptime_tree.nika` (`comptime_computed`, `comptime_lowered_units`), `crates/nikaia/src/comptime_run.rs` (`emit_unit`), `emit_item.nika` (`emit_item_package_traits`), `check_core_pilot.nika` (`check_core_field_copies_on`).
   - Fact: Build-time programs | Run `nikaia test --both-settings --filter X` in `tests/compiler` for `comptime`, `depend`, `option` and `trait`: 58, 40, 129 and 59 passed (2026-12-24, working tree of c05aa776).
   - Fact: Build-time programs | A dependency's own dependency is unknown at check unless the app names it too (NK1135, NK1245, NK2202, NK1127; 2026-12-24, working tree of c05aa776), so a three-package test must name it directly until that is fixed.
