1. **Cost:** compile cycles, about seven at 1.5 to 10 minutes each: two only fixed my own slips (NK2105/NK1102, a mixed-text map key), and one more was for `Bytes`, which I had not probed. Then the `view` test filter (over 10 minutes) and the interruption.
2. **Looked up:** the keep plan (`plan_of`, `untethered_*`, `made_arguments`, `decide_source` in `buffers.nika`), the lifetime choice in `emit_function.nika`, and D23 (file is `adr-tether-v1.md`, lower case).
3. **Checks:** `lower-std` and fixpoint, clippy, `it` modules, eight program-test filters, `--known`, unproved, pre-push. Wasted: one probe matrix on a stale binary after a failed build, one `it` run whose summary my grep cut off, one test loop killed at its background limit, and clippy run twice.
4. **One change:** `builder.md` should give the cycle as a script that stops when the build fails, and say that a comment or `.nika` slip costs a whole cycle, so review the diff before the first one.
5. **Issue lacked:**
   - `rules-gap`: the decision asks for a refusal but reserves no NK code, so the run could only end partial.
   - `rules-gap`: the decision does not say that the ledger's `returns` cannot tell a view of `o.w` from one read through `o.v`, which decides item 3's call case.
   - `knowledge: Lowering and lower-std | A struct literal made in a call and kept beside its own statement gets a slot (__made_N), not a keep; only a keep further out calls Keep::put.`
6. **Traps:**
   - Fact: Core | After an interrupted run is started again, `$NIKAIA_OLD` may be a copy of your own uncommitted draft; compare its sha256 with `target/fast/nikaia` and use an older `target/bins/<sha>` for fails-before runs.
   - Fact: Core | Grep `it` output for `^test result:`, since the module `result_source` matches a plain `test result`.
   - Fact: Lowering and lower-std | An `if`/`else` as a `match` arm whose branches end in `insert(..)` and an assignment passed `lower-std` but failed in rustc (E0308); write the arm as a block.
7. **Same area:**
   - Fact: Views and keeps | Which local goes into the caller's keep is decided by `untethered_returns` and `part_puts` in `buffers.nika`, written by `emit_stmt_late_puts`, and read back in `emit_core_field` (fba59546, 2026-12-27).
   - Fact: Views and keeps | `nikaia lower F.nika` on a scratch probe shows the keep and the lifetimes at once; `nikaia check --tethers F.nika` names what is kept.
   - Fact: Views and keeps | `nikaia test --both-settings --filter view` runs 641 tests and takes over 10 minutes, so give it a background timeout of an hour (2026-12-27, tree of fba59546).
