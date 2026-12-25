Result: done
Files: crates/nikaia-compiler/src/traits.nika crates/nikaia-compiler/src/lowered/traits.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/an_impl_parameter_the_target_does_not_name_is_refused.nika tests/compiler/tests/known/an_impl_parameter_the_target_does_not_name_is_refused.stderr tests/compiler/tests/an_impl_parameter_the_target_does_not_name_is_refused.nika tests/compiler/tests/an_impl_parameter_the_target_does_not_name_is_refused.stderr tests/compiler/tests/an_impl_argument_no_bracket_declares_is_refused.stderr
Commit: An impl parameter used in neither the trait's arguments nor the target is NK1403 (ADR-rust-traits-v1 D4)
Body: traits.nika generic_trait_refusals asks impl_parameters_used for each impl (inherent or of a trait): a bracket parameter that type_names_parameter finds in neither the target nor a trait argument (as a type, an argument, a part, a projection T.Item or a code result) is NK1403, so `impl[T] Shelf { .. }` no longer reaches rustc as E0207 (NK1343). Probe before: `impl[T] Shelf` passed check, run gave NK1343 "the type parameter T is not constrained"; after: NK1403 at the impl. A function's own unused parameter stays accepted (D4). an_impl_argument_no_bracket_declares_is_refused re-recorded: its `impl[T] Store[U] for Shelf` leaves T unused too and now also draws NK1403.
Fixes: #4119
Tests: known test failed on HEAD's binary (NK1343 E0207), moved by nikaia test --known; nikaia test --both-settings --filter impl 37 passed after the re-record; probes impl[T] Store[T] for Shelf and impl[T] Box[T] still run (2, 4), impl[T, U] Show for Shelf gives two NK1403; pre-push green incl. expectations (954 tests); clippy -p nikaia-compiler clean; lower-std fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An impl's bracket parameter that neither the trait's arguments nor the target name is refused as NK1403 at the impl, instead of reaching rustc as E0207 (ADR-rust-traits-v1 D4).
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 1.1G, disk 43G free, no new cache entry over 100 MB
Reviewed: 988750e561c844cd2fab63dd9bac20cd8db84da71ef8f4b7ae0798f4ce1d4d60
Pushed: local 45579bb5ea8a1be35153a36a15893a974562be54
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
