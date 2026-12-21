1. **Most cost:** waiting on `lower-std`. That was about 8 runs of 6–10 minutes each: two `--bounds` measurements, plus re-proving cycles that were repeated three times. One repeat came from a rustc error in my own `project_settings` rewrite; another came from finding the `match`-join defect after I had started a cycle, so I stopped it. The second cost was undoing `nikaia fmt`'s whole-file rewrites by patching my edits back onto HEAD's text.
2. **Looked up:** how to get the site list. It is not in `proved-last.txt`; you have to run `lower-std --bounds --asserts`, then awk the `bounds in` headers. I also read ADR-prover-walk-v1 D3 (when a borrowed parameter may lose its facts), looked up `FnArg.mutable`/`keep`, and found that `shape_bound_counts` exists.
3. **Checks:** both whole-toolchain bounds runs (needed). `check --bounds` on probes (cheap, decisive). A `--bounds-trace` through `check` on a compiler file: 10 minutes for two rows, wasted; a small probe would have shown the same. The 296 `.bounds` comparisons by script (useful), the `ledgers --check` run (it caught 4 stale ledgers), clippy, pre-push. The first `fmt` pass was wasted.
4. **One change:** builder.md should say that `nikaia fmt` currently reformats whole compiler files, so don't run it, or check its diff first. It should also say that each commit touching `lowered/` must include `lowered.rs`, so one commit per file is not possible.
5. **Issue:**
   - `broke I5`: the issue gave 166 sites from 0.0.1766, but the tree I started from had 106, and it listed no sites.
   - `rules-gap`: it gave no command that lists the sites one by one.
   - `knowledge: Prover | a match arm written as a bare return did not count as leaving, and the match join kept only facts about changed values.`
6. Traps for the next builder:
   - `Fact: Core | Every commit that touches crates/nikaia-compiler/src/lowered/ must list lowered.rs (its LOWERED_DIGEST), so changes to several files that need lowering go in one commit.`
   - `Fact: Core | target/fast/nikaia fmt rewrote whole compiler .nika files on 2026-12-15 (HEAD ede23bc3a); format a copy of HEAD's file and apply only the diff to it.`
   - `Fact: Prover | A bounds_walk change makes four ledgers stale (benches/lowering, examples/access-log, packages/logic, packages/yaml); run scripts/ledgers.nika -- --refresh and commit them.`
   - `Fact: Lowering | Rewriting a function that returns an owned String parameter from \`return if c { p } else { null }\` to a separate \`return p\` changed the lowered result to &'r str, which broke the Rust caller.`
7. For the next builder in the same work area:
   - `Fact: Ledger and bounds proofs | List the unproved sites of one reason with: lower-std --bounds --asserts > R; awk '/^bounds in /{f=$3} /REASON TEXT/{print f, $1, $2}' R.`
   - `Fact: Ledger and bounds proofs | On 2026-12-16 at 1d90bf9e, indexes proved were 4514/5355 and operations 2073/3012; the "fixed index" reason counted 0, against 106 at ede23bc3a.`
   - `Fact: Ledger and bounds proofs | Checking all 296 .bounds tests by check --bounds on copies took about 3 minutes, against about 10 for one --bounds-trace through check of a compiler file.`
