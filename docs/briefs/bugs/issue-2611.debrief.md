1. **What cost the most:** the lower-std/build cycle and its fixpoint check (about 10 minutes of wall time). There were few turns. I lost one turn reading the background output early instead of waiting for it to finish.
2. **What I looked up:** where the crate preamble is written (`emit_program_preamble` in `emit_program.nika`, `Needs::preamble` in `emit_needs.nika`). I also had to find that a test expecting no stderr carries an empty `.stderr` file, and that the warning shows on `run` but not on `check`.
3. **Checks run:**
   - Probe on `$NIKAIA_OLD`.
   - A plain-rustc test of where the `allow` must sit. It was decisive: the attribute on the `use` line does nothing.
   - The new test before the fix (old binary) and after (new binary).
   - The lower-std fixpoint.
   - A two-file package probe.
   - clippy on `nikaia-std`, fmt and pre-push.

   Nothing was wasted, but the fixpoint rebuild only confirmed what the cycle already showed.
4. **One change:** the issue template's probe should give the command as run (`nikaia run`, not `nikaia check`). The probe didn't reproduce on `check`, which cost a turn of doubt.
5. **What the issue lacked:**
   - `wrong I5: the Found says `nikaia check` prints the warning; only `nikaia run` (rustc) does, `check` is clean on HEAD ec494e376`
   - `knowledge: Lowering and lower-std | rustc's crate-root attributes for generated programs are written in two places, `emit_program_preamble` (one file) and `Needs::preamble(root)` (a package), and both need the same line.`
6. Fact: Probes | A test program that must print nothing on stderr carries an empty `NAME.stderr` beside its `.stdout`.
   Fact: Lowering and lower-std | A rustc lint that fires on an item (such as `hidden_glob_reexports`) is not silenced by an `#[allow]` on the `use` that causes it; it needs a crate-root `#![allow]` (`EMIT_PROGRAM_GLOB_SHADOWING`).
7. Fact: none
