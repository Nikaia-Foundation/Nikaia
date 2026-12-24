Result: done
Pushed: local 2e198411 b7bfbfc5
Body: check_core_stmt_handed_in now types an untyped let lambda by the fn field of a struct literal it is put into (`H { f: g }` and the shorthand `H { g }`), so the ADR-lambdas-v2 D5 example prints 5. A shorthand field now keeps the lambda (check_core_a_kept_shorthand, called from check_core_places_a_declared_field). Second commit, a defect already on HEAD: the first read of such a kept lambda was not marked in kept_fn_copies (#1031), so a second use drew NK1343.
Tests: a_let_lambda_typed_by_a_fn_field drew NK1245 on the unfixed binary; an_untyped_let_lambda_put_into_two_fields drew NK1245 there and NK1343 on the step-1 binary; both pass now. Filters passed with --both-settings: lambda 82/82, untyped 7/7, field 239/239, kept_fn 4/4. fmt, clippy and pre-push green; lower-std fixpoint stable.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A lambda bound by an untyped `let` and put into a field of fn type (`H { f: g }`, `H { g }`) is typed by that field and can be used twice, as ADR-lambdas-v2 D5 shows.
Issue: complete; the suspected cause was confirmed: check_core_stmt_handed_in looked only at call arguments.
Owner: none
Comment: none
Friction: two runs of the `field` filter showed about 10 transient "settings disagree" failures on a cold cache; each passed alone, and the third run passed 238/238; a background wait for one rerun hit its time limit and was stopped.
Disk freed: deleted the scratch binary copy; target/nikaia-project-tests is 1.4G, / has 6.3G free (84% used); no new cache entry over 100 MB.
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
