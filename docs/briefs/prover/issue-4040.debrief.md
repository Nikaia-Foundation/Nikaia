1. **Most cost:** looking for a test shape for item 2 (a fourth file that finds the same name). It took about 12 turns of reading `bounds_walk.nika` and `bounds_proven.nika` plus one rebuild with a temporary trace, only to find that no package can hold that shape. Second: the first `lower-std` took about 25 minutes, with another `lower-std` (not mine) running at the same time. A third cycle came from renaming the file to get past `walk-version`.
2. **Looked up:** how found returns are keyed (`Owner.method` for methods, the bare name for free functions); that duplicate names in a package are refused (NK1148); that `check --bounds` runs through `panics::infer` (via `proven_run`, which reads `across_of`); which file prefixes pre-push counts as walk files.
3. **Checks:** the four touched tests under both settings, `packages/logic --bounds` before and after (about 4 minutes and 50 s), clippy, the `contracts::` unit tests, pre-push, the `lower-std` fixpoint. Wasted: the first pre-push, red on `walk-version` because of the file name, which cost one more cycle. The early `nikaia check` of the one `.nika` file checked the whole compiler crate and ran past the tool timeout.
4. **One change:** the issue's *Files* should not offer a `bounds_*.nika` name for code outside the walk; or builder-facts should say which prefixes `walk-version` watches.
5. **What the issue lacked:**
   - `wrong I5`: item 2's test needs two files that find one name, which NK1148 refuses for free functions, and method returns are keyed by type.
   - `rules-gap`: an issue that proposes a new file name has no rule telling it to check that name against pre-push's walk-file prefixes.
   - `knowledge: Prover | found returns are keyed by the bare name for free functions and Owner.method for methods, so two files never find the same key today`
6. Traps:
   - `Fact: Prover | A new crates/nikaia-compiler/src file named bounds_*, prove*, prover_*, fold_bound or emit_locals makes pre-push's walk-version demand a WALK_VERSION raise; give code that is not the walk another name.`
   - `Fact: Core | nikaia check on one crates/nikaia-compiler/src/*.nika file checks the whole crate and runs past the 120 s tool timeout; run it in the background, or let the cycle's first lower-std report refusals.`
7. For the next builder in *Ledger and bounds proofs*:
   - `Fact: Ledger and bounds proofs | The package proof plan is in crates/nikaia-compiler/src/package_plan.nika (bounds_package_plan, _handed, _taken), followed by contracts/panics.rs infer (#4040, cde27bebd).`
   - `Fact: Ledger and bounds proofs | nikaia check --bounds packages/logic/src/main.nika: 1915 indexes 993 proved, 1072 operations 615 proved, 2026-12-19 at 51a9271a9 and cde27bebd, about 50 s warm, 3m48s cold.`
   - `Fact: Ledger and bounds proofs | A temporary env-gated eprintln of founds[at].returns keys in infer, rebuilt without lower-std, shows each file's found-return keys in one build.`
