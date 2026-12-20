Result: done
Files: crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/c_library_method_takes_bytes.nika tests/compiler/tests/c_library_method_takes_bytes.stdout
Commit: cexport: an exported method's lent parameter is passed by reference, counted after self (ADR-284 D5, ADR-views-v5 D1)
Body: cx_lent asked lends_in (a library method's answer, always false for a receiver-taking contract) at the position among the C parameters, which leave self out, while the ledger signature holds self first; it now asks lends_in_own at position+1 for a method, as the checker's callers of lends_in_own do. Both suspected causes held. Fixed shapes, each NK1343 before: a method taking Bytes, two Bytes, a payload-free enum, an extern struct by value; a callback method built before (it uses cx_code_at_once, not cx_lent). Free functions answer as before (lends_with's receiver gate is open for them either way).
Fixes: #4151
Tests: new c_library_method_takes_bytes (--both-settings, blessed; on $NIKAIA_OLD the same program fails with NK1343 "mismatched types" at each method wrapper); nikaia test --filter c_library / bind_ / c_export green (3+3+1); cargo test it c_library:: 6 passed; clippy clean; pre-push green (expectations 964)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An exported method that takes `Bytes`, a payload-free `enum` or an `extern struct` builds as a C library: the wrapper lends the value as the method takes it (#4151).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 61269bfee439cc3fc314ee8ddf826968f52e44611360c9e503d4b31214055ba8
Pushed: local 73bb7653632e87cc96d1011e823d6098fe51464d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
