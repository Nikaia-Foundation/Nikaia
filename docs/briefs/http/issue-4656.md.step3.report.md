Result: partial
Files: crates/nikaia-compiler/src/ledger_ops.nika crates/nikaia-compiler/src/lowered/ledger_ops.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/text_tiers_write.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/text_tiers_write.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/migrate.rs crates/nikaia/src/modules.rs crates/nikaia/src/sysroot.rs crates/nikaia/src/text_tiers.rs tests/compiler/tests/a_dependency_calls_the_package_beneath_it.nika tests/compiler/tests/a_dependency_calls_the_package_beneath_it.stdout tests/compiler/tests/a_view_a_dependencys_method_hands_back_is_handed_on.nika tests/compiler/tests/a_view_a_dependencys_method_hands_back_is_handed_on.stdout
Commit: A package is checked with what its ledger says of the packages beneath it (#4656)
Body: Two compiler defects met by packages/http over packages/http1. A dependency's own files were checked without the entries of the packages beneath it, so a program over a two-deep dependency refused the middle package's calls (NK2202 on its `sync` calls, and a type nothing could tell); they now read them out of the middle package's ledger. And a method of another package that hands back a view was read as owned text, so handing it on drew NK1104; the text tiers now read the signature in the ledger. The Rust changed in crates/nikaia/src only hands the ledger's table through.
Part: #4656
Tests: a_dependency_calls_the_package_beneath_it and a_view_a_dependencys_method_hands_back_is_handed_on pass at both settings; each failed on the unfixed compiler (NK2202, NK1104)
Gate: green
Changelog: A package that depends on another package can hand on the views its methods return, and builds as a dependency of a third.
Reviewed: b6465a4980c89ddffebdf55c9d4be28fc4250995aed308e36d32314f1b58de8e
Pushed: local 6b77a2f7fdf82cae7773344e1fb95a262782d67e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
