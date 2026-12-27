1. **What cost the most time:** waiting on the build cycle. The old binary's `lower-std` passed the 120 s tool timeout and moved to the background. After that came the build, the second `lower-std` and the fixpoint check. My first probe matrix also cost a round: `collections::BTreeMap[String, i64]()` is NK1117, so the map has to be built with a typed `let`.
2. **What I looked up that the brief could have handed me:** where map-read copies are recorded (`copied_reads`, `map_read_sites`), and how the emitter uses them (`.copied()` in `emit_expr.nika`). I also had to find the `let` path that makes a map read a view (`of_a_map` in `check_core_stmt.nika`).
3. **Checks run and which were wasted:**
   - Run: the probe matrix on the old and new binary, the old binary's `lower-std`, the build, the second `lower-std`, a rebuild plus `lower-std` with md5 for the fixpoint, both new tests in both settings and on `$NIKAIA_OLD`, the `map_read` and `arm` filters, clippy on `nikaia-std`, and pre-push.
   - Wasted: the `--bless` run, which wrote no `.stderr`.
4. **One change that would have saved the most:** builder.md should tell you to run the first `lower-std` with `run_in_background`, not only the full cycle, since it passed the 120 s tool timeout.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not name the `let` side (`of_a_map` in `check_core_stmt.nika`) that the all-reads half of the supervisor's decision needs. It named only `arms_meet_at_null`.
   - `knowledge: Probes | a map in a probe is built as let mut m: collections::BTreeMap[K, V] = collections::BTreeMap(); collections::BTreeMap[String, i64]() is NK1117 "i64 isn't declared".`
   - The suspected cause in the issue was right.
6. Traps the next builder will meet too:
   - `Fact: Probes | collections::BTreeMap[String, i64]() is NK1117; build a map with a typed let and collections::BTreeMap().`
   - `Fact: Core | nikaia test --bless --filter NAME writes no .stderr for a new refusal test; write it from nikaia check FILE > NAME.stderr run in tests/compiler.`
   - `Fact: Lowering and lower-std | the cycle's first $NIKAIA_OLD lower-std after a check_*.nika edit passed the 120 s tool timeout (2026-11-22, HEAD 7f34ccfbe); start it in the background.`
7. For the next builder in the same work area (map reads in the checker):
   - `Fact: Map reads (checker) | a map read copied out is marked in facts.copied_reads, which the emitter writes as .copied() (emit_expr.nika); a let of a read becomes a view through of_a_map and map_views in check_core_stmt.nika; arms are joined in arms_meet_at_null in check_arms.nika (2026-11-22, commit 1b43b554).`
