Result: blocked
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_sync_f_method_called_from_a_sync_method_settles.nika tests/compiler/tests/a_sync_f_method_called_from_a_sync_method_settles.stdout
Commit: A sync(f) method called from code that does not pause is settled, and awaited from code that pauses
Body: A call of a method whose sync its lambda decides (ADR-288 D31) got neither nikaia_std::rt::exec::settled(...) nor .await, unlike a free function's call, so rustc refused the lowered call (NK1343, "expected `&[Tok]`, found `&impl Future`"). The method path of emit_core_calls.nika now decides it as the free call does. This blocked the port's Codegen::with_plain_calls, which is sync(f), from being called by the compiler's sync emitter.
Pushed: local efb5e43b8c949b735acba461e979d20381fc8546
Tests: the new test a_sync_f_method_called_from_a_sync_method_settles passes --both-settings and FAILED on the unfixed binary ea76e90f9 (NK1343 mismatched types); tests/compiler --filter sync: 252 passed; clippy clean; the cycle's lower-std fixpoint is clean
Gate: green
Deviation: none
Found: winnow-grammar's Nikaia port at 831e1c2 promises no sync on its entry points, so the compiler's emitter (sync throughout) cannot call it: `fn expand(text: String) -> String sync throws { let mut out = ""  for block in grammar_macro::macro_blocks(grammar_macro::tokens(text)) { out.push_str(grammar_macro::grammar_impl(block)) }  return out }` draws NK2202 "`expand` is `sync`, but it calls `grammar_macro::grammar_impl`, which can pause"; it should be accepted, per Part II 12.1 (a caller in another package relies only on a declared sync). The fix is ready as local commit 1b34c1b on PR #85's branch: add sync to tokens, macro_blocks, grammar_impl, generate_rust, Codegen::generate, generate_rules, generate_rule, generate_stream_fns, stream_async_fns, stream_each_fn, frame_attr, frame_check and validate, and make Codegen::with_plain_calls sync(f). Pushing it was refused: the proxy answered 403, keywan-ghadami/winnow-grammar is not in this session's authorized repositories. With it plus this run's compiler fix, the same probe runs on HEAD's binary and prints "refused: Indirect left recursion detected (unsupported): a -> b -> a"
Needs: the port's sync promises above pushed to winnow-grammar PR #85's branch (or the session given push access to keywan-ghadami/winnow-grammar), then #3925 pinned at that new head instead of 831e1c2
Changelog: A method whose sync its lambda decides now runs when called from code that does not pause; before, the Rust it became was refused.
Issue: meets I1-I13; To build 1 names a pin (831e1c2) whose entry points cannot be called from the sync emitter, so step 1 needs a newer head of PR #85
Comment: #3925 Blocked on the port: at 831e1c2 winnow-grammar's entry points promise no sync, so the emitter cannot call them (NK2202). The patch is 13 `sync` promises plus `Codegen::with_plain_calls` as `sync(f)`; it is local commit 1b34c1b, and pushing it was refused (403, no access to that repository). The compiler half is done: a sync(f) method called from code that does not pause is now settled. The emitter change was written and then backed out, not committed: the block's text is expanded in emit_grammar_body through grammar_macro::macro_blocks/tokens/grammar_impl, a refusal becomes EmitRefused at the item's span, EmitOut::replace_from keeps one map entry for the block, and the three `use winnow_grammar::grammar;` preambles go.
Owner: none
Friction: git push to keywan-ghadami/winnow-grammar from this session got a 403 from the proxy, so a winnow-grammar change cannot be made from a builder run
Disk freed: none removed; target/nikaia-project-tests 578M, / 47G free of 252G, no new cache entry over 100 MB
Reviewed: ad6bc3486a96cdeacfa8ccf1d5940c51f6064f9321c8dfcea3b95679c0e59a25
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Needs: #4104
