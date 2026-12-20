1. **Most time:** rebuilding a hand-edited generated `game.rs`. `nikaia build` writes it again on every build, so I set up a plain cargo workspace with the same profile. After that, the assume variants all counted exactly the same, and I needed several rounds of IR and asm reading (`--emit` inside a virtual workspace, then finding where the `.s`/`.ll` files went) to show that LLVM had dropped the assumption.
2. **Looked up:** how `index::get`/`at` check an index (a signed index checks both `>= 0` and `< len`), `proven::read` in `proven-index`, and game.nika's manifest. The 4342 debrief gave the build recipe, which saved time.
3. **Checks:** 13 callgrind counts (5 Nikaia variants, 8 plain Rust), plus asm/IR diffs. Partly wasted: `gc`, `gd` and `ge`/`gf` each confirmed the same 793,703,169, so one variant would have done. Also wasted: the plain `check`/`break` variants, and an objdump grep that found nothing useful.
4. **One change:** a decision that rests on an LLVM mechanism ("hand the range to LLVM") should first get a 15-minute measured probe from the supervisor or the builder, before it is written as the decision. Here it would have shown that the unroll depends on the `flip[i]` exit.
5. **What the issue lacked:**
   - `wrong I7`: the decision's cause, "LLVM loses the k < 16 range", is false. The unroll comes from `flip[i]`'s panicking exit, which has a constant trip count.
   - `broke I5`: the 174.2 aim was never measured as reachable.
   - `rules-gap`: a perf decision is not required to cite a measured experiment of the decided form.
6. **Traps:**
   - Fact: Ledger and bounds proofs | `core::hint::assert_unchecked` of a proved bound gives LLVM no trip count: it was dropped from fannkuch_bytes's optimised IR and changed no instruction (2026-12-20, eafbb4dc4).
   - Fact: Ledger and bounds proofs | LLVM fully unrolls a short loop only when one of its exits has a constant count, such as a panicking check on an ascending index; proving that check away can lose the unroll.
   - Fact: Measuring | To A/B an edit of generated code, copy `target/nikaia/gen/<pkg>/<pkg>.rs` into a plain cargo workspace with `target/nikaia/build/Cargo.toml`'s profile; it counts the same as `nikaia build` (658,806,786 both).
7. **Next builder in this area:**
   - Fact: Benchmarks Game | fannkuch_bytes x86-64, n 10, at eafbb4dc4 (2026-12-20): HEAD 658,806,786 (181.5 a permutation); `flip[i]` checked + `flip[j]` proved 617,733,781 (170.2); both proved 793,703,169 (218.7); only `flip[i]` proved 909,696,110.
   - Fact: Benchmarks Game | Count with `NIKAIA_RUNTIME_CONFIG=runtime.toml valgrind --tool=callgrind BIN 10` (runtime.toml holds `io-method = "blocking"`) and divide by 3,628,800.
