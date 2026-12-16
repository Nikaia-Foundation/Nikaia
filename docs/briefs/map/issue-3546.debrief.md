1. **Most cost:** the Ir regression. Three callgrind rounds, plus parsing `--dump-instr` output by hand, to find that LLVM had moved the stored-key fallback's length branch out of the probe loop. The bootstrap build was second (new contracts plus the new `map.rs` arm), followed by bisecting the grammar test's NK1343.
2. **Looked up:** where `par_fold` runs its pieces (`grammar.rs` `in_pieces`, `par.rs` `on_workers`, winnow-grammar on rayon), the contract format for a primitive (`std.contracts`), and that a raw pointer cut gives `Array` (no `u64_le`) while `simd::load` gives `Fixed[u64, 2]`. Also that `raw::address` to an integer is NK2307, and that std's hash tests run with `nikaia test --std`.
3. **Checks:** the 172 map tests, the new test, `test --std` and the callgrind A/B were all useful. Wasted: the first test run of a draft written with `0..18` (inclusive range, panic) and a `runtime --project` test attempt.
4. **Change that would save most:** for an order with an expected figure, builder.md should require a measurement of the smallest prototype before the full build (as it already does for a stop threshold). A hand-written masked lookup would have shown the +Ir in one round.
5. **What the issue lacked:**
   - `wrong I7: the expected "15 to 20 Ir fewer" is unmarked and false; measured +37 Ir, −0.37 mispredicts`
   - `broke I7: no settling check offered for the cost claim`
   - `knowledge: Core | callgrind annotation attributes inlined branches to unrelated library lines (convert/num.rs); per-instruction counts need --dump-instr=yes`
   - `rules-gap: no rule asks an issue to state whether the map stores keys as slices or words, which decides the reachable Ir`
6. **Traps:**
   - `Fact: Core | A new std.contracts primitive called from a runtime .nika needs a bootstrap: build the binary with any Rust caller of the new lowered items held back, lower-std, then restore and build again.`
   - `Fact: Core | Nikaia's `a..b` is inclusive (lowers to `a..=b`); write `a..<b` for exclusive.`
   - `Fact: Core | A function reaching `raw::from_address` touches everything, so `assert(f(..))` on it is NK1194; bind the answer with `let` first.`
   - `Fact: Lowering | An inline length-class fallback inside a map compare is hoisted by LLVM out of the probe loop and mispredicts per lookup; keep it `@inline(never)`.`
7. **For the next builder in this area (Measuring):**
   - `Fact: Measuring | examples/1brc.nika at codegen-units=1, user-pool=1, 1M rows (target/brc-bench/measurements-1000000.txt), 2026-12-15 at 7bdcbf11c: 154,550,676 Ir, 1,016,984 mispredicts; draft wip/issue-3546-d14: 191,963,966 Ir, 642,580.`
   - `Fact: Measuring | Before figure: NIKAIA_SYSROOT=<git archive HEAD>/crates with $NIKAIA_OLD; after: target/fast/nikaia; both with RUSTFLAGS='-C debuginfo=1 -C strip=none' and callgrind --branch-sim=yes.`
