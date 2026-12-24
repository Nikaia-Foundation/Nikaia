Result: done
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia/src/contracts/mod.rs
Commit: The methods that only read a struct of views are asked for at the call, not gathered up front
Body: Red step was perf `check.gate`, +2.48 % per token (limit 2 %). a51f8b03 gathered `read_by_method` over every method in `result_package` before any walk (11.3 M to 21.9 M instructions on `gate.frozen`); it was green alone and red once merged with develop's larger `std.contracts`. `every_method_reads` in `views.nika` now answers the same question at the call that needs it; the set and its Rust field initializer are gone. `check.gate` is 1115.8 M, +1.51 % per token; develop's compiler counts the same (1115.8 M), so the lane adds nothing now.
Pushed: local 0fe9025e33644e158aa637fa23464dfaafa249a1
Tests: `perfgate --only check.gate,check.chain` green; `nikaia test --both-settings` filtered on views, kept, lent, struct_of, keeps, ref_field: all passed (805); `it` `views::` 50 passed; clippy clean; pre-push green (expectations 1097); `unproved.nika --check` current
Gate: green
Deviation: develop's compiler was built in place from its versions of the lane's files to measure it, then the files were restored
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: `check.gate` counted by hand differs by 20 % with the proof cache; only an empty `NIKAIA_CACHE_DIR` with `NIKAIA_FRESH_WALKS=1` matches the gate. `develop` stands at +1.5 % of the 2 % on x86, and its x86 perf job did not run in CI run 51634712706, so the next small growth turns a lane red.
Disk freed: none
Reviewed: 2a9f51ffa9a64e00dc78154ef6a7535b2daf7834866dde392c1630950a7c0225
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
