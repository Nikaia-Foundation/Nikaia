Result: partial
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered.rs
Commit: views: a Unit reads the package's owned_results and read_by_free in place, not a copy per unit
Part: #4371
Body: `Unit` holds `package: ref ResultPackage` (the form `Asked` already uses) in place of its own copies of `owned_results` and `read_by_free`; `plain_unit` clones no package-wide set, and the three readers (views_a_local_struct, descend, rsrc_method) read `unit.package.*`. No Rust: the empty `ResultPackage` literal in contracts/mod.rs is unchanged, since the struct's fields are. Cold lower-std of a HEAD copy (NIKAIA_LOWER_TIMES, summed over all packages, 946c78000 old vs this build, one run each, wall time): result_sources 2.909 s -> 0.375 s, places_stored 7.244 s -> 4.154 s, ledger total 85.1 s -> 78.3 s; the ~4 s left in places_stored is package_view_fields, item 2.
Pushed: local 6a9155173cab2aee750698ae1f71cc38fec84d4c
Tests: cold lower-std of two HEAD copies, $NIKAIA_OLD vs the new build: `diff -rq` of the crates trees empty (byte-identical lowered output); lower-std fixpoint holds (only lowered/views.rs and lowered.rs' digest change); 892 view/tether/stores/borrow tests of tests/compiler (`grep -l` as the issue says) ok on target/fast/nikaia; cargo fmt --check clean; clippy -D warnings clean.
Gate: green
Deviation: item 2 (ledger-wide halves of package_view_fields / package_variant_types made once in ResultPackage) not built: the issue's own check fails, the units' interners are not shared, so a `Type` converted with the first unit's interner names other Symbols in every other unit.
Found: none
Needs: supervisor decision: item 2 of #4371 needs a package-wide interner for the units (each file is parsed with its own `ParseContext::default()`, crates/nikaia/src/parser/mod.rs:859, so `tier_written_type` interns `Type.name` into that unit's own `InternerContext`), or a cached form of the ledger types that holds no Symbol (e.g. names as text, converted on lookup), before package_view_fields' 4 s can move into ResultPackage
Changelog: none (no output changes; lower-std's result-sources rounds no longer copy two package-wide sets per unit)
Issue: wrong I7: item 2's premise that the ResultPackage interner may serve every unit is false: InternerContext is an Arc per parse (winnow-grammar da60154 src/interner.rs:126), and parse_unrefined makes a fresh one per file, so converted Types are per-unit
Comment: #4371 Item 1 built (Unit holds `package: ref ResultPackage`; result_sources 2.9 s -> 0.4 s, places_stored 7.2 s -> 4.2 s summed over a cold lower-std). Item 2 stopped at its own check: each file is parsed with its own interner (parser/mod.rs:859, `ParseContext::default()`), so a `Type` converted once in result_package would carry the first unit's Symbols into every other unit. It needs a decision: a package-wide interner, or a Symbol-free cached form of the ledger types.
Friction: none
Owner: none
Disk freed: two scratch HEAD copies (~200 MB) deleted; target/nikaia-project-tests 2.0G, / 17G free (77%), no new cache entry over 100 MB
Reviewed: 7dd40ae34bc30cc4edc8f207161d3a04c151153a364cb0e27e325ac8c199f269
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-20: accepted; item 1 built (result_sources 2.9 s -> 0.4 s, places_stored 7.2 s -> 4.2 s); item 2 filed as #4382 (convert a ledger type on lookup, with the unit's own interner)
