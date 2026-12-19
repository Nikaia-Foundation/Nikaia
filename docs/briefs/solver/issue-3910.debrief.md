1. **What cost the most:** the user cache of walks. After the build, `check --bounds` still said "checked" for a2, because the cached walk from the old binary was served. That cost about 8 turns: varying `--bounds-trace`, reading `report_checked` and `proven_kept_or_walked` in `bounds.rs`, and finally finding `NIKAIA_FRESH_WALKS`. The second cost was one wasted build cycle: the narrowed-optional lowering defect showed up only as a rustc error in my own lowered file.
2. **Looked up:** ADR-prover-found-facts-v1 D1, D2, D11; where element claims are proposed (`derived_element_claims` / `derived_element_lets` in `bounds_derived.nika`); `WALK_VERSION` and its D19 rule; how a `.bounds` test is written and how `known/` handles one.
3. **Checks run:** the probe matrix (a–g, m, n) on the old binary, three build cycles, the `--both-settings` filters (`derived`, `bounds`, `element`), `nikaia test --known` and pre-push. Wasted: the first cycle (the `!= null` narrowing form), plus the `fmt` run on `bounds_derived.nika`, which rewrote unrelated hunks and had to be undone by hand.
4. **One change:** in builder.md, under Probes: "after a prover change, run every `--bounds` probe with `NIKAIA_FRESH_WALKS=1`; kept walks are keyed by `WALK_VERSION`'s major, not by the binary, and a change to the walk raises it."
5. **What the issue lacked:**
   - `broke I7`: no cause marked.
   - `wrong I5`: the probe passes inline literals, and the site it names (`emit_seeds.nika`) is a map-value shape, not the probe's parameter-list shape. That site already carried a guard (227568cb5).
   - `knowledge: Ledger and bounds proofs | the probe's shape is D2's derived precondition on a parameter, proposed only in derived_element_claims`.
6. **Traps:**
   - Fact: Ledger and bounds proofs | `check --bounds` after a rebuild may serve a walk kept by an older binary of the same `WALK_VERSION` major; `NIKAIA_FRESH_WALKS=1` (or any `--bounds-trace` line in the file) shows the real result.
   - Fact: Ledger and bounds proofs | a change to a `bounds_*`/`prove*` file must raise `WALK_VERSION` in `bounds_proven.nika` (pre-push `walk-version`), x where it may prove less.
   - Fact: Lowering and lower-std | an optional narrowed by `!= null` and handed by value (`m.insert(k, l)`) lowers as `l.as_ref().unwrap()` and rustc refuses it; in a tools file use `?? continue`.
   - Fact: Core | `bounds_derived.nika` is not in `fmt` style: `nikaia fmt` rewrites unrelated hunks there, so keep only your own lines.
7. **Same work area:**
   - Fact: Ledger and bounds proofs | parameter element claims (`0 <= s[..]`, `s[..] < m.len()`) are proposed in `bounds_derived.nika` `derived_element_claims`/`derived_element_lets`; a `for x in s` is read since e3927695 (2026-12-16), a map parameter's values are not yet.
   - Fact: Ledger and bounds proofs | without a trace the `--bounds` report takes `proven_kept_or_walked` (`crates/nikaia/src/bounds.rs`), the ledger's or the user cache's kept proof, never a fresh walk.
