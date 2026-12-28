Result: done
Tests: three new compiler tests pass in both settings (`a_long_list_is_summed_in_blocks_to_the_same_sum`, `a_long_sum_ends_at_the_element_that_overflows`, `a_loop_that_only_adds_a_list_is_lowered_to_blocks`); only the last fails on the old compiler, the other two pin behaviour that must not change; the 54 compiler tests with a loop of this shape (these three included) and the 404 language tests pass; the crate's 3 cargo tests and Miri pass; callgrind at 100000 numbers of both signs gives 2.35 instructions an element (before 5.0), and lists below 48 elements pay 2 more
Gate: green
Deviation: step 3 (the test for no negative number) sits inside the primitive and so came with the commit of step 1; the primitive is `pub = false`, so its `.nika` test reaches it through the loop, not by a direct call; the commit of step 1 also takes `tests/language/nikaia.lock`, which gained the new crate; I installed the rustup components `miri` and `rust-src` for the nightly toolchain, for the unsafe crate's check
Found: for `Array::fill(-3)` the help of NK1101 suggests `-3.fill()`, which looks like wrong advice; quoted from my notes, not run again at the end
Needs: none
Changelog: A loop that only adds up a list's `i64`s takes about half the instructions or fewer on long lists on x86-64, and an overflow still ends the task at the same element with the same message.
Issue: complete
Owner: none
Comment: #557, new Rust under ADR-platform-layer-v1: the crate `crates/unsafe/sum-blocks`, and `num::sum_blocks` with the constant `SUM_BLOCKS` in `crates/nikaia-std/src/num.rs`; the same holds for #125
Friction: a wait loop of mine whose `pgrep -f` pattern matched its own shell, so it ran to its limit of about 590 s; after it, `unproved.nika -- --check` still needed several minutes more
Pushed: local 522e3e07c3e9f2f5f377a89d8bed690226cb35ea
Commit: Fixes #5310: the counts of a sum in blocks, which set its length to 48
Files: Cargo.lock crates/nikaia-std/Cargo.toml crates/nikaia-std/src/num.rs crates/nikaia-std/std.contracts crates/unsafe/sum-blocks/Cargo.lock crates/unsafe/sum-blocks/Cargo.toml crates/unsafe/sum-blocks/README.md crates/unsafe/sum-blocks/src/lib.rs docs/specification/adr/adr-218.md tests/language/nikaia.lock crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs tests/compiler/tests/a_long_list_is_summed_in_blocks_to_the_same_sum.nika tests/compiler/tests/a_long_list_is_summed_in_blocks_to_the_same_sum.stdout tests/compiler/tests/a_long_sum_ends_at_the_element_that_overflows.nika tests/compiler/tests/a_long_sum_ends_at_the_element_that_overflows.stderr tests/compiler/tests/a_long_sum_ends_at_the_element_that_overflows.stdout tests/compiler/tests/a_loop_that_only_adds_a_list_is_lowered_to_blocks.nika tests/compiler/tests/a_loop_that_only_adds_a_list_is_lowered_to_blocks.stdout docs/specification/adr/adr-checked-sum-blocks-v1.md
Fixes: #5310:

> Issue #5310 is finished, in three local commits; the last one carries `Fixes #5310`. A loop that only adds up a list's `i64`s now adds long lists in blocks. An overflow still ends the task at the same element, with the same message and line.
> 
> **The counts** are callgrind instructions for a whole `total`, using what `nikaia build --release` generates:
> 
> | elements | 0 | 10 | 47 | 48 | 100 | 1000 | 100000 |
> |---|---:|---:|---:|---:|---:|---:|---:|
> | before | 4 | 57 | 242 | 247 | 507 | 5007 | 500007 |
> | both signs | 6 | 59 | 244 | 211 | 339 | 2445 | 235236 |
> | no negatives | 6 | 59 | 244 | 188 | 292 | 1953 | 185627 |
> 
> - **Long lists:** 100000 numbers of both signs take 2.35 instructions an element (limit 2.4).
> - **Short lists:** a list below 48 elements pays 2 more than today (limit 3).
> - **Where blocks start:** at 48 elements, the first length I counted that is cheaper for either sign.
> - **Test for no negatives:** I kept it. A first negative at element 300 costs 318 more at 1000 elements, which is less than one block.
> 
> The full table is in the README of `crates/unsafe/sum-blocks`, and the decision record names the 48.
> 
> **How I checked it**
> - **New tests:** there are three, run in both settings. They cover the sums against a `checked_add` loop, overflow in the first, middle and last block in both directions, and which loops get blocks. The last one fails on the old compiler. The other two pass there too, because they pin behaviour that must not change.
> - **Existing tests:** the 54 compiler tests with a loop of this shape (the three new ones included) and the 404 language tests pass.
> - **Gates:** clippy, pre-push, the census of unproved checks, and Miri on the new crate are clean.
> 
> **Built differently from the issue**
> - The test for no negatives sits inside the primitive, so it came with step 1.
> - The primitive is not public, so its `.nika` test reaches it through the loop.
> 
> **Good to know**
> - **Very large numbers:** a long list whose elements are all around ±2^60 now costs about 7.5 instructions an element instead of 5.0, because every block falls back to the plain loop.
> - **Loops left as they were:** `xs.iter().sum()` and `for i in 0..<n { all += of[i] }` are outside this decision.
> - **Other architectures:** they keep the plain loop. The crate type-checks for wasm32, but I ran nothing there.
> - **Rust added (for #557 and #125):** the crate `sum-blocks`, plus `num::sum_blocks` and the constant `SUM_BLOCKS` in `num.rs`.
> - **Census:** the compiler's count of unproved checks fell, so `scripts/unproved.nika -- --refresh` can write it lower. I left that alone.
> - **On this machine:** I installed the rustup components `miri` and `rust-src` for the nightly toolchain.
> 
> **Also seen, not touched:** for `Array::fill(-3)` the compiler's help (NK1101) suggests `-3.fill()`, which looks like wrong advice.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
