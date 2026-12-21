Result: done
Files: packages/logic/src/sv_xor.nika docs/solver-research.md packages/logic/nikaia.derived
Partial: packages/logic/nikaia.contracts
Commit: sv_xor: the XOR gathering keys clauses by numbers, not text
Body: sv_xor_gather and sv_xor_subsumer build no String. A clause's atoms or literals hash to the wrapping sum of a mix of each (no sorting needed), into a HashMap[u64, u32] that holds a hash's first entry; a list holds the next entry per hash, and each hit is compared against the clause it names. HashMap, not BTreeMap: no order is read from the maps (out keeps the groups' first-clause order), and a u64 key's lookup is O(1). A first pass counts clauses per atom hash in a Vec[u8], saturating at 255; a clause whose count is below max(2, 2^(k-2)) is not grouped. short_of is built only when a group survives, and only over the atoms of surviving groups. No sorted copies are kept (each group member is sorted into one reused buffer), and the per-group lists are reused too. A first try with HashMap[Vec[u32], u32] keys gave 269.7 M on hardware-verification (344 k key allocations); the hashed keys replaced it. Before and after figures are in docs/solver-research.md section 7.1.
Fixes: #4473
Tests: nikaia test in packages/logic (pin 73dea255) 128 passed, 0 failed, after the driver's merge 465e966a8; nikaia test --filter xor 4 passed. Rod under callgrind to 30,000 conflicts, before (0058ae6da) and after: the same decisions, propagations and log steps on all three files, and termination-analysis gathers the same 854 XORs with the same pivots and row additions. sv_xor_gather inclusive: bitvector 255.8 M to 4.4 M; hardware-verification 2,300.3 M (15.15 %) to 91.0 M (0.70 %); termination-analysis 77.9 M to 7.2 M. pre-push green (warnings: none above the census). No compiler change, so no build, lower-std, clippy or fails-before run.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The XOR gathering keys clauses by hashed numbers, not text, and skips atom sets that occur only once: on hardware-verification/d672bdbc it fell from 2.30 G instructions (15 % of a run to 30,000 conflicts) to 91 M (0.7 %), and the gathered XORs are unchanged.
Issue: complete
Owner: none
Comment: #4457 sv_xor_gather and sv_xor_subsumer in sv_xor.nika were rewritten under #4473 (number keys; the subsumer now takes clauses, short_of: HashMap[u64, u32], short_clause and short_next). xor_propagate was not touched.
Friction: a driver merge (MERGE_HEAD from 03:55, my edit stashed) ran in the middle of my measurement, so one rod build and one package run measured the tree without my change; I rebuilt the rod from a git archive copy to measure it.
Disk freed: scratch git-archive copy and callgrind outputs (about 1 GB); target/nikaia-project-tests 430M, / 47G free, no new cache entry over 100 MB
Reviewed: 758c656e7bf16463c44adbe4da0d4df8f175962c996a77aed1258e65e9fd70d6
Pushed: local ce900a3516acfe0ad7e8d0d38f2634854feee009
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
