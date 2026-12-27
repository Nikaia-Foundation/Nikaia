1. **Most time:** waiting on the build cycle (old `lower-std`, build, new `lower-std`, fixpoint build), about 25 minutes. Next was `nikaia fmt` rewriting about 60 unrelated lines: I had to put HEAD's copies back and re-apply my edits.
2. **Looked up:** where NK1116 is raised for `let x: u8 = 300` (`constant_fits` in check_numbers5.nika, 9 callers), the shapes of `Expr::Tuple` and `Ty::Tuple`, and the `??`-fallback call in check_core_ops.nika that already did the same for a fallback. The Found named `constant_fits` only as a "perhaps".
3. **Checks run:** probes on the HEAD binary; the new tests on `$NIKAIA_OLD` (they failed there, as they should); the cycle plus fixpoint; the two tests with `--both-settings`; clippy; pre-push with `expectations`. Wasted: one `tail --pid` wait call that ran into the 600 s timeout, and `nikaia fmt`, whose output I had to undo. `--bless` makes no new `.stderr`, so I wrote it from `nikaia check`'s output.
4. **One change:** Core says "`nikaia fmt` every `.nika` you change … it rewrites only your lines". That was false today. It should say: check `git diff --stat` after fmt, and if fmt rewrote foreign lines, keep HEAD's style.
5. **What the issue lacked:**
   - `wrong I7`: making `number_asked` recurse was not the path. The real cause was that `constant_fits` had no tuple case and the catch never called it.
   - `knowledge: Core | A checker change that makes a tuple part a "use" (ADR-285 D24) also types open literals in returned tuples across many lowered files (0u64, let mut x: i64), so expect lowered diffs beyond your own files.`
6. **Traps for the next builder:**
   - `Fact: Core | nikaia fmt on check_core_flow.nika and check_numbers5.nika (2026-12-15, f086d0bd8) dedented continuation-if bodies on ~60 lines it should not touch; restore HEAD and re-apply only your hunks.`
   - `Fact: Probes | nikaia test --bless does not create a missing .stderr; write it from nikaia check FILE run in tests/compiler.`
   - `Fact: Core | NK1116 for a value beside a type goes through constant_fits (check_numbers5.nika); a new place a type stands beside a literal calls it there.`
7. `Fact: none`
