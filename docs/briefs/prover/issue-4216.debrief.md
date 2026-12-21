1. **Most time:** two traced cold runs of logic, about 4 minutes each, plus two builds. My first run used the wrong command: `check --bounds` with no FILE gives exit 2. The first trace also lacked caller labels and thread ids, which cost the second build and run.
2. **Looked up:**
   - The cold-check recipe from #4013: a git-archive copy of the package, `NIKAIA_NO_CACHE=1`, an empty `XDG_CACHE_HOME`, `check --bounds src/sv_simplex.nika`.
   - The meaning of the `keep` codes 5–11 in `proofs_answers.nika`.
   - The callers of `proven_opened` in `bounds_report.rs`.
   - The ADR-369 D4 amendment of 2026-12-16 on trial walks.
3. **Checks:** both trace runs were needed. The first showed that no searching pass ran (124 of 124 adopted). The second matched each walk to its caller. Only the run without a FILE argument was wasted.
4. **One change:** the brief could give the exact cold-logic command and say that a temporary `eprintln` in `lowered/*.rs`, reverted after, is the quick trace. Editing the `.nika` would re-prove std, 10+ minutes.
5. **What the issue lacked:**
   - `wrong I7`: it guessed `bp_pre_walks`'s two passes. Its own guard `proofs_nothing_held` skips the book-alone pass when the book holds no traces, and logic's book holds traces, so the guess was cheap to rule out by reading the code first.
   - `broke I5`: "units 33 and 122" was not defined (which counter, in which run), and no command was given.
   - `knowledge: Ledger and bounds proofs | one check --bounds of a package runs bp_pre_walks from bounds_found, and from proven_opened once for report_checked and once for unproved, the latter inside proofs::apart with no rule seeds`.
6. **Traps:**
   - Fact: Ledger and bounds proofs | `check --bounds` needs a FILE even inside a package; run `check --bounds src/sv_simplex.nika` in a copy of packages/logic to check the whole package.
   - Fact: Core | a temporary trace patched into `lowered/*.rs` costs one fast build of about 1 minute; copy that binary out, restore the file at once (a later `lower-std` overwrites it), and rebuild from HEAD at the end.
7. **For the next builder in Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | 2026-12-19, 5004c9db8, cold logic `check --bounds src/sv_simplex.nika` (NIKAIA_NO_CACHE=1, empty XDG_CACHE_HOME, 236 s wall): bp_pre_walks walk time is 147.1 s in 14 proven_opened calls, 26.3 s in 35 bounds_found calls, and 0.0 s in 75 unhanded bounds::proven calls.
   - Fact: Ledger and bounds proofs | 2026-12-19, 5004c9db8: sv_simplex.nika's opened pre-walks search from every candidate (42.0 s and 39.6 s), against 3.1 s for its seeded found walk; key files are crates/nikaia/src/bounds_report.rs (`report_checked`, `unproved`) and crates/nikaia/src/bounds.rs (`proven_opened`).
