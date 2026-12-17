Result: done
Files: crates/nikaia-compiler/src/traits.nika crates/nikaia-compiler/src/lowered/traits.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_generic_trait_named_without_its_arguments_is_refused.nika tests/compiler/tests/a_generic_trait_named_without_its_arguments_is_refused.stderr
Commit: Generic traits, step 3: a trait named against its parameters is NK1399
Body: D2 (traits.nika arguments_counted, run from generic_trait_refusals): each bound of a fn, an impl method, a struct, a trait, a trait method and an impl slot, and each impl head, is counted against the parameters the trait declares (a file of the program, else the ledgers' trait_params, else 0 for a ledger trait without parameters); a trait nothing declares fails open (Part III C.4); a compiler-built parameter with no bound_args list is not asked. The help writes the trait's parameters. No Rust added; fmt only on my own hunks (traits.nika carries fmt drift from HEAD).
Fixes: #3962
Tests: new a_generic_trait_named_without_its_arguments_is_refused (.stderr, 3 NK1399) FAILED on $NIKAIA_OLD (accepted all three), passes on the new build; tests/compiler --filter generic_trait/trait/impl/bound 197 passed; lower-std fixpoint clean; pre-push green incl. expectations (922 tests); clippy -p nikaia-compiler clean; probe of too many arguments (`impl Store[i64, i64]`, `[S: Store[i64, String]]`) gives NK1399 each
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Generic traits, step 3 (ADR-generic-traits-v1 D2): a generic trait named without its arguments, with too few or too many, in a bound or an `impl`'s head, or a trait without parameters named with brackets, is refused with NK1399, whose help writes the trait's parameters
Issue: complete
Owner: none
Comment: none
Friction: a helper named `counted` collided with check_words.nika's (NK1148 package-wide), one lower-std round
Disk freed: scratch probes removed; target/nikaia-project-tests 942M, / 48G free, no new cache entry over 100 MB
Reviewed: be2b5b00a2d4ff76072b1f703437b082f2226d01bcc4bd7068aa891b05d7f29c
Pushed: local af9eca4bc8d37f9bcd7c55c5529bec00bef4cb9e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6RDY3EtrD4ZRK99tJ
