1. **Most time:** the three build cycles (lower-std, build, lower-std) and the check-all run over 116 candidate files (more than 10 minutes, mostly on `benches/lowering/source.nika`). After that, the old-binary check of that bench file (about 10 minutes) only to show it was already refused.
2. **Looked up:** the ADR-374 D3 wording, the spec's NK1214 row, and the Rust test `crates/nikaia/tests/it/text_positions.rs`, which pinned the removed behaviour. That `t[..]` does not parse, that an open range reaches the checker rewritten as `a..<t.len()`, and that lower-std rewrites `packages/logic/nikaia.{contracts,derived,lock}`.
3. **Checks run:** the three cycles, the `text_positions` it tests, the filtered `tests/compiler` runs, `tests/language`, the fails-before run on `$NIKAIA_OLD`, fmt, clippy and pre-push. Wasted: the old-binary check of the bench corpus (a plain `head` showed it was frozen), and cycle 3, which only restored message wording I should have kept in the first edit.
4. **One change:** builder.md should say that a change to a package's `.nika` and to the checker share one `lowered.rs` digest, so both go in one commit. My step-wise reports were refused, and planning for that up front saves that time.
5. **What the issue lacked:**
   - `broke I4`: "After #743" names the parent issue, which cannot close first; it reads as a dependency that blocks forever.
   - `broke I4b`: the test `t[..]` does not parse (`Expected expression here, but found ]`).
   - `broke I8a`: no measured count of the sites to migrate; most of the 330 hits were the frozen bench corpus.
   - `wrong I4a`: `indexing.nika` was already migrated.
   - `rules-gap`: no rule tells an issue to name the Rust tests that pin the behaviour it removes (`text_positions.rs`).
6. **Traps:**
   - `Fact: Lowering | A change to a package's .nika (packages/logic) also rewrites its nikaia.contracts, nikaia.derived and nikaia.lock and the lowered/logic files, and lowered.rs's one digest makes it one commit with any checker change.`
   - `Fact: Tests and the gate | benches/lowering/source.nika is a frozen corpus the old binary already refuses with about 800 errors; leave it out of repository-wide migrations and checks (2026-11-22, 281f8dad).`
   - `Fact: Core | To find every site a new refusal hits, run nikaia check with the new binary over the files a grep of the form selects (xargs -P4); lower-std covers std and its dependencies, but stops at the first refused dependency.`
7. **Work area:** `Fact: Text positions | A text bracket cut is refused in check_core_places_text_cut in crates/nikaia-std/src/compiler/check_core_places.nika; an open range reaches it as a..<t.len() (2026-11-22, 17bb9736).`
