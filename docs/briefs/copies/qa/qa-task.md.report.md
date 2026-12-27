Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs tools/grammar_move/src/actions.nika tools/grammar_move/nikaia.contracts tools/grammar_move/nikaia.derived tests/compiler/tests/no_copy_of_a_dependencys_variant_text_is_named.nika tests/compiler/tests/no_copy_of_a_dependencys_variant_text_is_named.stdout
Commit: NK1350 is silent on a text out of a dependency's variant; tools/grammar_move drops the copy it rightly names
Body: Red warnings step: `group_at` handed back a copy its callers mostly read, repaired with `nikaia fix`. For `ident_at` the repair did not check (NK1104), since the text walk reads variant payloads of its own package only, so NK1350 no longer names a text bound by an arm of a dependency's variant. Red `--test it` step (`examples/http` checks nothing): only an untracked, ignored `examples/http/target/` left in this checkout since `packages/http` moved; deleted, no commit needed.
Pushed: local 5297521f34b2d342f942fa884f767b6dc0f82b15
Tests: new test fails on the binary before the fix (`warned: true`), passes with `--both-settings`; `nikaia test --project tests/compiler` filters hands_back 58, copy 105, clone 56, grammar_move 1 passed; `it examples::` 5 passed; clippy and pre-push (expectations 1289, derived, warnings) green
Gate: green
Deviation: none
Found: A text payload of a dependency's enum cannot be handed back as a view, no decision needed (ADR-views-v5 D12, as for an enum of the package). Probe, `nikaia check` in `app`: `lib/nikaia.toml` `[package] name = "toks" version = "0.1.0"`, `lib/src/lib.nika` `pub enum Tok { Ident(String), Num(i64), }`, `app/nikaia.toml` package "app" with `[dependencies] toks = { path = "../lib" }`, `app/src/main.nika` `use toks  fn name(t: ref toks::Tok) -> String? { return match t { toks::Tok::Ident(s) => s, else => null, } }  fn main() throws { let t = toks::Tok::Ident(f"a{1}")  let n = name(t)  match n { s => println(s.bytes.len()), null => {}, } }` (one statement or arm per line) draws NK1104 "returning a view of a `String`"; expected: checks and prints `2`, as with `Tok` in another file of `app`. Cause suspected: `payload_text` / `tier_beside_fields` in text_tiers.nika see the package's files only. When fixed, `hb_binds_a_dependency_variant` goes.
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the `--test it` red was a stale ignored build directory of a moved example in the lane checkout; `examples::no_example_is_neither_run_nor_declared` reads directories, not tracked files
Disk freed: none; target/nikaia-project-tests 2.6G, / 9.4G free (87%)
Reviewed: 13f65fa2647bc5ee0f210f3bdaaace51efcc236148ee46c06ab18730500b5dc2
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDszPZR54iygcv7nMH6
