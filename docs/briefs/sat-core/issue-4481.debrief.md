1. **What cost the most:** two caches made the fix look broken. A walk the old binary had saved, and the program lowering cache, kept printing `at(j)` for probe files I had lowered before. That cost about 15 turns and two extra builds with temporary `eprintln` traces. Running a `lower-std` while the background cycle's second one was still going added doubt too.
2. **What I looked up that the brief could have given:**
   - `nonnegative_locals` in `emit_locals.nika` and its "spoil every call argument" rule.
   - Where the emitter picks `(x) as usize` over `at(x)`.
   - `CheckFacts::mut_args` and `relent_args`.
   - The `WALK_VERSION` x.y rule (D19).
   - That walks are cached under the major version only (`bounds.rs` `walk_key`).
   - That `NIKAIA_FRESH_WALKS` and `lower --no-cache` bypass them.
3. **Checks:**
   - Useful: the issue's `--bounds-trace`, small probes on `$NIKAIA_OLD`, `nikaia test --known`, the fails-before run, pre-push (expectations and area tests), clippy, the fixpoint `cmp`.
   - Wasted: the first `--bounds-trace` run of the whole package (48 s, most output irrelevant), and the debug builds that only showed a cache hit.
   - Also wasted: `nikaia run k.nika` by hand. Outside `nikaia test`, `current_exe` is not the compiler.
4. **One change:** a Core line in builder-facts saying that a probe of lowering after a compiler change needs `NIKAIA_FRESH_WALKS=1 nikaia lower --no-cache`, or a file never lowered before.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the `bounds_walk.nika` walk of a store. The walk already held `j >= 0`; the cause was `nonnegative_locals` spoiling `j` at `truncate(j)`.
   - `broke I5`: it gave no small probe that fails. Its "small shape" passed because it had no call taking `j` after the loop.
6. **Traps the next builder will meet:**
   - Fact: Probes | Kept walks are keyed by `WALK_VERSION`'s major only, and the lowering cache can also serve output from before a fix, so a probe of a prover or emitter change needs `NIKAIA_FRESH_WALKS=1 nikaia lower --no-cache F.nika` or a file never lowered before.
   - Fact: Probes | Inside a test program, `env::current_exe()` is the compiler only under `nikaia test`; run by hand with `nikaia run` it is the compiled program, so test such a test through `nikaia test --filter`.
   - Fact: Lowering and lower-std | `nonnegative_locals` (`emit_locals.nika`) decides `(x) as usize` against `index::at(x)` for every index, and changing its rule re-lowers about 60 tool files and std's runtime, so plan a full fixpoint cycle.
7. **Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | The never-negative counters come from `bounds_proven.nika` (`counted` gives them to the emitter through `known_nonnegative`), and `nonnegative_locals(body, context.handed)` drops only a local passed to a `mut` parameter (`handed_mut`); `null` means the old drop-every-argument rule (2026-12-21, commit 15d7b9ab).
   - Fact: Ledger and bounds proofs | `WALK_VERSION` was 9.4 after commit 15d7b9ab (2026-12-21); raise y for a change that only proves more, x for one after which a kept walk may be wrong.
