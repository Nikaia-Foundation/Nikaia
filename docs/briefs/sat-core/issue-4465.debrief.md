1. **What cost the most:** four `lower-std`/build cycles of about 10 minutes each, because a `bounds_*.nika` change makes `lower-std` re-prove std. One cycle was lost to an NK1102 slip (a view `String` passed as a `BTreeMap` key), and one to a warnings-census refusal of the `ref String` parameters I had added. Two probe rounds were lost to the stale proof book under `~/.cache/nikaia/run/`, which kept showing "checked" after the fix.
2. **What I looked up:** ADR-prover-walk-v1 D3–D5 (elements as names, and how they are forgotten), and how the #3285 unnamed-length path worked (`bounding_length_unnamed`). I also had to trace the forget functions (`bounding_element_hit`, `bounding_forget_*`) and `proofs_trace_adopted`. A pointer to D5 and to `bounding_index`/`bounding_lin` in `bounds_walk.nika` would have saved about 15 turns.
3. **Checks:**
   - Useful: the probe matrix (11 shapes, sound and unsound), the 11 nested-index tests, the two `.bounds` re-records, the `packages/logic` suite, clippy, pre-push, and diffing `check --bounds scripts/drive.nika` against `$NIKAIA_OLD`.
   - Wasted: one full pre-push run twice (I ran it a second time in the same command), the first `packages/logic` suite run (the compiler changed again after it), and the cycle that failed on NK1102.
   - Also: I edited files with a throwaway Python script. Nothing from it was committed, but the Edit tool would have been the right choice.
4. **One change that would save the most:** builder.md should say: "after a compiler change, probe a scratch file under a fresh name, or with `--search-unproved`. A book written by an earlier `nikaia run` of the same file is adopted and hides the fix."
5. **What the issue lacked:**
   - `wrong I7`: the Found says "nothing in the loop changes its length". The real loop pushes into `self.watches[l]`, and that push is what keeps its checks. The probe left the push out, so fixing the probe does not fix `propagate_clauses`.
   - `rules-gap`: the issue's probe was a reduced shape and does not name the statement in the real target that matters (the `push` at line 533).
   - `knowledge: Lowering and lower-std | a bounds change makes every lowered file whose proofs change move (15 files here), and a regression shows as a removed proven::add in the lowered diff`.
6. **Traps:**
   - Fact: Probes | `nikaia check --bounds F.nika` adopts the proof book an earlier `nikaia run F.nika` left in `~/.cache/nikaia/run/F-<hash>/`, so after a prover change, probe a copy under a new name or pass `--search-unproved`.
   - Fact: Core | A new function's `ref String` parameter draws NK1261 and turns pre-push's warnings census red; write plain `String`.
   - Fact: Lowering and lower-std | Counting `proven::add`/`index::at` lines added and removed in `git diff crates/nikaia-compiler/src/lowered` shows a prover regression in seconds, before any test runs.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Element names (`xs[f]`, `xs[f].len()`) are forgotten through `bounding_element_hit` (place `list|at|rest`, with `at == "[]"` for a write into an inner list since 0058ae6d) and renamed to unnamed old values by `bounding_unnamed_old`.
   - Fact: Ledger and bounds proofs | `cd packages/logic && nikaia check --bounds --bounds-trace sv_sat.nika:506 src/sv_sat.nika` takes about 41 s (2026-12-21, on 73dea255 plus this fix) and shows each goal with its facts.
   - Fact: Ledger and bounds proofs | On 2026-12-21 (0058ae6d), `sv_sat.nika` proves 64 of 149 indexes (counted mid-run, before the `bounding_unnamed_old` step). The watch loop's `[i]`/`[j]` reads stay checked because of the push to `self.watches[l]` (D5 forgets every element's length on it), which needs a "a push only grows" rule like ADR-prover-found-facts-v1 D16.
