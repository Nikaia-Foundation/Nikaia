1. **Most turns:** the Found's `count` probe already passed on develop, because it came from a #1628 draft binary. I had to build new failing shapes (`% 4` under a `j >= 0` guard, `u8 / 64`) before I could even start. After that, the most time went to a second lower-std/build cycle, because pre-push's `walk-version` step went red after the first one.
2. **Looked up:**
   - how `bounds::proven` keys `Proven.indices` (`node_key(base)` = `id_of(base)`);
   - where the NK1302 findings are pushed (`prover_outside_index` → `prover_outside_record`);
   - that `CheckWalkedPasses` is implemented by the Rust `Host` in `check/host.rs`, and how `nonnegative` reaches the walk;
   - that `WALK_VERSION` in `bounds_proven.nika` must be raised when the walk's files change.
3. **Checks run and wasted:**
   - Useful: the known-defect test committed alone; `--bounds` and plain runs of the positive and negative probes; the `--known` move; a filtered `test --both-settings` (493 passed); fmt; clippy; pre-push; two lower-std fixpoints.
   - Wasted: the first full cycle, made stale by the `WALK_VERSION` raise. Also `cargo test --lib check::`, which ran 0 tests.
4. **Change that would have saved the most:** builder.md, or the facts for prover issues, should say: "any change to a `bounds_*`/`prover_*`/`check_walked` struct raises `WALK_VERSION` before the first build". That would have saved one whole cycle.
5. **What the issue lacked:**
   - `wrong I5`: its probe (the `count` program) gives no NK1302 on develop, so it did not reproduce the defect.
   - `broke I7`: "move the refusal to `check_walked.nika`" left out that the walk's results reach `check_walked` only through a host method. One Rust host method was needed after all.
   - `knowledge: Lowering | the bounds walk's per-index results reach Nikaia only through a CheckWalkedPasses host method in crates/nikaia/src/check/host.rs`.
6. **Traps:**
   - `Fact: Lowering | changing a file the bounds walk reads (prover_claims, prover_walk, check_walked, bounds_report) turns pre-push's walk-version red until WALK_VERSION in bounds_proven.nika is raised, so raise it before the first build.`
   - `Fact: Core | packages/parser-generator/nikaia.proofs shows modified without any edit of yours, so leave it out of Files:.`
7. **For the next builder (Ledger and bounds proofs):**
   - `Fact: Ledger and bounds proofs | an OutsideIndex record now carries base (id_of of the list node, -1 for an operation or a call) and by_ranges; check_walked_outside_ranges marks a record proved, and drops its NK1302, when bounds::proven's indices hold its base (35f23793, 2026-12-20).`
   - `Fact: Ledger and bounds proofs | an index reached through a call is not matched against the walk (base -1, because node ids are per file); on develop such shapes did not refuse anyway (2026-12-20, 35f23793).`
   - `Fact: Ledger and bounds proofs | WALK_VERSION is 12.0 since 35f23793 (2026-12-20).`
