1. **Most turns:** the cherry-pick of the saved commit. Develop had reformatted the checker and emitter files, so most hunks conflicted. I reapplied them by hand and regenerated the lowered files. Second was measuring: my first callgrind run used an unoptimized build, so I had to set `opt-level = 3` in the project's `nikaia.toml` and run every measurement again.
2. **Looked up:**
   - ADR-text-reuse-1 had been archived into ADR-text-representation-v2 (D34/D35), so I had to find where D42 belonged.
   - The ledger test requires a `std.contracts` entry for every new function in `bigint.nika`, including private helpers like `added_in`.
   - How to run memcheck with `NIKAIA_RUNTIME_CONFIG` set to blocking IO.
3. **Checks run:**
   - Useful: the two new tests and replace's three tests under both settings, the bigint tests, the ledger test, the logic package test, clippy, fmt, pre-push, and `tethers_narrate_consuming_twins` on the old binary (it failed, as it should).
   - Wasted: the first, unoptimized callgrind run; one `lower-std` cycle repeated after a script path that was relative to the wrong directory.
4. **One change:** a rebuild brief should say which files changed shape since the saved commit and order "reapply by hand, regenerate lowered" up front. Cherry-picking first costs a whole conflict round.
5. **What the issue lacked:**
   - `wrong I5`: it names ADR-text-reuse-1 as the home of the new paragraph, but that ADR is archived; the decisions live in ADR-text-representation-v2 (D34/D35).
   - `wrong I5`: it quotes the spike's 7 % gain for the spigot; on develop at `32db5abd` the gain is 2.1 % of instructions, because develop's `add` already got cheaper.
   - `rules-gap`: it does not say the twins need ledger entries, which leaves them reachable from user code (#2837).
   - `knowledge: Measuring | a Nikaia project builds at debug opt-level unless its nikaia.toml sets [build.x86_64-linux] opt-level = 3`.
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | every fn added to a std .nika, private helpers included, needs a std.contracts entry, or the ledger test the_shipped_std_ledger_agrees_with_its_nikaia_sources fails.`
   - `Fact: Core | a saved commit older than a reformat of the checker or emitter files does not cherry-pick cleanly: reapply its .nika hunks by hand and regenerate lowered/ with lower-std, never resolve conflicts in lowered files.`
7. **For the next builder in this area:**
   - `Fact: Performance | consuming twins: the table is emit_call_consuming_twin in emit_core_args.nika, the facts set is consumed_last_uses (check_facts.nika), and receivers are marked by check_core_method_consumes and a_let_handed_to_itself.`
   - `Fact: Performance | perf_bigint_spigot, callgrind at opt-level 3, 2026-12-05: 25,391,974 → 24,869,965 Ir and 20,974 → 18,083 allocations (memcheck), before → after commit 32db5abd.`
   - `Fact: Performance | logic an_lra_pivot_past_i64_resumes_in_bigint, 2026-12-05: 16,119,411 → 16,032,466 Ir and 35,740 → 35,240 allocations, before → after commit 32db5abd.`
