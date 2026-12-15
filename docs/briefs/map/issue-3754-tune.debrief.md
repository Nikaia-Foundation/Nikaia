1. **Most cost:** the compiler cycles. My prover change could not be lowered until I ran an extra bootstrap round, because `lower-std` stops at the runtime table's new precondition before it writes the prover. Then a change to `bounds_*` re-proved all of `std`, and the wait went past 10 minutes. After that came tracing why the `insert_at` precondition was refused: reading the prover's code and ADR-269 D16 and D20 took about 15 turns.
2. **Looked up:** how a precondition is written (an `assert` at the top of the body, ADR-269 D5 and D20). That a `pub` method's precondition may not name private fields (D16). That a `mut self` field the body changes is never a precondition (`prover_walk.nika`, #2816). Also the previous run's measuring script in `/tmp/claude/3754s` and the switch patch, which I found only by luck.
3. **Checks run:** `check --bounds` and `--asserts` on `table.nika` (cheap, useful), callgrind across 7 workloads, the map, block, budget, drain and hash tests on the switched sysroot, and pre-push twice. Wasted: the first `lower-std` cycle (refused, no output), the pre-push I ran while rebuilding the binary, and the first 1brc measurement (the symlinked input leaves the root).
4. **Change that would have saved most:** the issue should keep its measuring script and the 1brc input path in the repository (`benches/map/measure.nika`), not in a scratchpad.
5. **What the issue lacked:**
   - `rules-gap`: *What is left* 1 orders `insert_at`'s guard as a precondition without a probe showing one can be written; it can't (a `mut self` method, private fields of a `pub` method).
   - `rules-gap`: item 2 names the cause ("inlines less") with no settling check. The profile shows `str/pattern.rs`, `str/iter.rs`, `cmp.rs` and a per-row `memcmp` growing, not the table's code.
   - `knowledge: Measuring | the switched map is measured from a git-archive sysroot with the patch applied plus the lowered table copied in, so the shared checkout's std is never touched`.
6. **Traps:**
   - `Fact: Core | lower-std stops at the first refused runtime .nika file, so a prover change that a runtime file's new precondition needs takes a bootstrap round with that assert removed.`
   - `Fact: Lowering | an assert at the top of a mut self method over a field the body changes is never a precondition, and a pub method's precondition may not name private fields (ADR-269 D16).`
   - `Fact: Lowering | let x: simd::Fixed[u8, 16] = unsafe { simd::load(..) } draws NK1245; put the let inside the unsafe block.`
   - `Fact: Measuring | a program built with [trust] files = true refuses a symlinked input file ("leaves the root"), so copy it.`
7. **For the next builder in this area:**
   - `Fact: Map table | files: crates/nikaia-std/src/runtime/table.nika, benches/map/README.md, and the switch patch in the #3754 comment of 2026-12-13.`
   - `Fact: Map table | measure: a git-archive sysroot of HEAD (before) and HEAD plus the patch plus the lowered table (after), each workload built at opt-level 3 and codegen-units 1, run under callgrind with NIKAIA_RUNTIME_CONFIG set to io-method blocking.`
   - `Fact: Map table | 2026-12-14, eded14a3 against bee8ec24 hashbrown: knuc +3.2 %, churn +3.2 %, std_map brc +4.9 %, 1brc +3.8 %, naive +10.3 % (410.6 M against 372.1 M Ir), k-nucleotide -7.9 %.`
