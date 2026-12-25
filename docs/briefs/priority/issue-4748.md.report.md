Result: done
Files: benches/vcf/README.md benches/vcf/nikaia-vcf/src/main.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/check_main.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_main.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/10-nikaia-light.md docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_parameter_of_main_nothing_reads_is_warned_about.nika tests/compiler/tests/a_parameter_of_main_nothing_reads_is_warned_about.stderr tests/compiler/tests/a_parameter_of_main_nothing_reads_is_warned_about.stdout tests/compiler/tests/a_parameter_of_main_that_starts_with_an_underscore_is_refused.nika tests/compiler/tests/a_parameter_of_main_that_starts_with_an_underscore_is_refused.stderr tests/compiler/tests/an_option_of_main_nothing_reads_fails_under_deny_warnings.nika tests/compiler/tests/an_option_of_main_nothing_reads_fails_under_deny_warnings.stdout 
Commit: A parameter of `main` that nothing reads is a checker warning, and one that starts with `_` is refused
Body: `NK1430` (warning) names an option or a subject of `main` that nothing in the body reads; it is asked at the body's end from the checker's own uses of the binding, so a shadowing `let` is no read, and `let _ = name`, a field's shorthand and a `dsl` block count as one. `nikaia check` shows it, `--deny-warnings` denies it, and rustc's unused-variable warning is not repeated for that parameter. `NK1431` refuses a parameter of `main` whose name starts with `_`. Part I 5.5 has the bullet, Part III the two rows. The vendored benches/vcf/nikaia-vcf never reads its option `stats`, so the warnings census went red: it gets the one line `let _ = stats`, and the README says so.
Fixes: #4748
Tests: new a_parameter_of_main_nothing_reads_is_warned_about, a_parameter_of_main_that_starts_with_an_underscore_is_refused, an_option_of_main_nothing_reads_fails_under_deny_warnings (all three fail on $NIKAIA_OLD, pass at both settings); let_underscore_under, an_unused_name, deny_warnings, cli_words, a_name_that_keeps, bench_history_vcf, bench_vcf_tsv, corpus_shares, fmt_holds_over; `it` accepted_compiles, diagnostics, specification, main_parameters (31 passed); clippy; lower-std fixpoint; pre-push
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A parameter of `main` that nothing reads, such as an option `stats` the program accepts and ignores, is the checker warning `NK1430`: `nikaia check` shows it and `--deny-warnings` refuses it. Read it, remove it, or ignore it with `let _ = stats`, which leaves `--stats` as it is. A parameter of `main` whose name starts with `_` is refused (`NK1431`), since its flag would be `---stats`.
Issue: broke I11 (built): the vendored `benches/vcf/nikaia-vcf/src/main.nika` never reads its `stats` option, so the new warning turns the warnings census red unless that file changes too; the issue does not name it
Friction: none
Disk freed: none; test cache 2.7G, 34G free, one entry over 100 MB (rlib 1524 MB)
Reviewed: 7b579f2dd4ea7aaef4c9a28697f35f8a46fe481685b7e19064cecaca2213a3ef
Pushed: local 57193fd9fd1b6d5636f1c68aa8c69dcd623885f2
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
