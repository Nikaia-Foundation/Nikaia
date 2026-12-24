1. **Most cost:** very little. The one real trap was a cached build hiding rustc's warnings: I changed the literal and rebuilt to make sure it was really gone. After that, I went back over the commit report once to take the hashes out.
2. **Looked up:** that the program crate root allows `unused_parens` (`EMIT_PROGRAM_GLOB_SHADOWING` in `emit_program.nika`), and which commit added it (`git log -S`). Also that a "no warning" test needs an empty `.stderr` (the lookup has this).
3. **Checks run:** the probe with `$NIKAIA_OLD` (cached, then fresh), `nikaia lower` to see the brackets, the dated `git log` searches, the binary scan of `target/bins` for a pre-fix binary (none found), the test with `--both-settings`, pre-push, and the commit dry run. Wasted: the first, cached probe run, since it could not show a rustc warning.
4. **One change:** builder.md should say that a probe judging a rustc warning must force a fresh rustc compile, by changing a literal. A cached build shows no warnings.
5. **Issue:**
   - `wrong I7`: it suspects `emit_core_raw_place`, but the warning was already silenced on purpose by the crate-root `unused_parens` allow (#3558) when the issue was filed.
   - `knowledge: Probes | a Found about a rustc lint should first be checked against the crate-root allow list in emit_program.nika and project_batch.nika.`
6. Facts:
   - `Fact: Probes | A rerun of an unchanged program comes from the build cache and prints no rustc warnings, so change a literal before judging "warns" or "no warning".`
   - `Fact: Lowering and lower-std | Program crates allow hidden_glob_reexports, unused_unsafe and unused_parens at the root (EMIT_PROGRAM_GLOB_SHADOWING, emit_program.nika; project_batch.nika), so these lints never reach the user.`
   - `Fact: Core | target/bins holds only recent HEAD binaries, so a fails-before run against a fix older than about a week needs a build of that commit.`
7. `Fact: none`
