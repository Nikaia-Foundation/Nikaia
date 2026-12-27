Result: done
Files: tests/compiler/tests/a_parameter_named_like_a_function_of_another_file_is_compared.nika tests/compiler/tests/a_parameter_named_like_a_function_of_another_file_is_compared.stdout
Commit: A parameter named like a function of another package file is compared as the parameter under ==
Body: The Found does not reproduce on 6a790ae8a. Checks run on a git archive HEAD copy, uncached (`NIKAIA_LOWER_CACHE_SALT` fresh, `lower-std --sysroot COPY/crates`), each lowered without a refusal: in ledger_text.nika `if crate_name == "crate" && ...` in description_text; a private and a pub fn with `for (name, contract) in ledger.functions { if crate_name == "crate" && !contract.public {..} }`; an owned `crate_name: String`; a `sync` fn; a `let crate_name`; `"crate" == crate_name`; `!=`; a lambda `fn(n) { n == crate_name }`; and a sync fn in cli_commands.nika. Their lowered Rust compares the &str (`crate_name == "crate" && !contract.public`). The checker reads a local before a function (`check_core_expr_variable` in check_core_expr.nika asks `state.lookup` before `function_as_a_value`), as Part I's shadowing asks. No fixing commit found: the #2233 run's report is gone from docs/briefs, and the log since 4b32c00fd has no commit on name lookup; the run that filed it may have used an older binary or a shape it did not record. The new test pins the shape in a two-file package (`nikaia run`, prints 1 and 10).
Fixes: #2296
Pushed: local 2b98b1c31f43da23dd10be1d59aec158a53b5400
Tests: new a_parameter_named_like_a_function_of_another_file_is_compared green with --both-settings; it passes on the unfixed tree too (nothing to fix, the probe already passes on develop)
Gate: green
Deviation: the fixing commit is not named: no commit since the #2233 run touches the checker's name lookup, and the shape could not be made to fail on HEAD
Found: none
Needs: none
Changelog: none
Issue: broke I5: the Found gave no runnable probe, only one line of a draft that is no longer in the tree, and no binary or commit, so the failing shape cannot be rebuilt
Owner: none
Comment: none
Friction: none
Disk freed: scratch HEAD copy (about 1 GB); target/nikaia-project-tests 2.4G, / 6.5G free, no new entry over 100 MB
Reviewed: 7741ce5c8efc7faf1cb0aaf7367841ee9b442b6067a34f31ca92ca30aed2b996
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
