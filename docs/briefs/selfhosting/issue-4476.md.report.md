Result: done
Files: crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/known/a_list_of_views_filled_by_push_keeps_nothing_beside_a_push_of_its_own.nika tests/compiler/tests/known/a_list_of_views_filled_by_push_keeps_nothing_beside_a_push_of_its_own.stdout tests/compiler/tests/a_list_of_views_filled_by_push_keeps_nothing_beside_a_push_of_its_own.nika tests/compiler/tests/a_list_of_views_filled_by_push_keeps_nothing_beside_a_push_of_its_own.stdout
Commit: A call on a local list of views is a Vec's in the keeps column (#4476)
Body: Traced: keeps.nika keep_method_arguments found no owner for out.push(value) of a local let mut out: Vec[ref Expr] (context.types holds parameters only), so the package's EmitOut::push, SvSteps::push and TermArena::push were candidates, keeps_lent_into_a_list_of_views was skipped and the library push kept value; CheckState::value_leaves kept value, and through leaves_hand_on_lent_names the Found's new function made check_core_expr keep expr. New keeps_list_of_views_owner gives such a local the owner Vec (ADR-text-representation-v2 D2, ADR-views-v5 D12/D16). Known test committed first (f26ef1bd), moved by --known.
Fixes: #4476
Tests: known test failed before the fix (line 4 got keeps = ["value"]), green after on --both-settings; it keeps:: 33 passed; lower-std fixpoint, only keeps.rs changed; the Found's change on an uncached git-archive copy now lowers with no NK2105 (only check_core_flow.rs gains the function); clippy and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A local list of views filled by push no longer keeps the parameter it lends when the package has its own method named push (#4476).
Issue: ok; the suspected keeps_its/keeps_at were not the cause: the wrong keep came from keeps_uses_of's own evidence (keep_method_arguments owner lookup)
Owner: none
Comment: #4393 The keeps fix for #4476 has landed locally: check_core_flow_copied_lent_arms lowers on it with no NK2105.
Friction: a single program derives no keeps column (only a package's contracts do), so the probe of the issue reproduced only inside a scratch package, after env-gated traces in lowered keeps.rs (removed)
Disk freed: scratch copies and traced binaries removed; target/nikaia-project-tests 3.0G, / 14G free of 252G (80% used); no new cache entry over 100 MB
Reviewed: fbae79cb23d5cdcd8e33df58bf1a0c4a746b5a0d42174a49b4aa77ac34bbd54d
Pushed: local 10d18d0ac63439abdb974b68f3d5a53d74f39170
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
