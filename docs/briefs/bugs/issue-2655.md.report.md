Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/option_kept_literal_text.nika tests/compiler/tests/option_kept_literal_text.stdout
Commit: A name bound to a literal and put into a variant or struct written out in a call's option is text of its own
Body: Cause traced: the text-tier walk (text_tiers.nika tier_expr, Call/MethodCall/SafeMethod arms) never walked a call's option values, only the special option rules (std_option_lists, own_option_containers, program_option_texts), so `E::T(text)` or `W { s: text }` inside an option never flowed `text` into a kept part and `let text: String = "a"` stayed a view the checker refused (NK1106). New option_values walks each option value with tier_expr as call_kinds walks arguments. Probe `use std::process` / `fn main() throws { let text: String = "a\n"; let out = process::run("cat", []; stdin: process::Input::Text(text)); print(out.stdout) }` gave NK1106 (help `.clone()`), now prints `a`; the unannotated form still draws NK1106 with help `declare let text: String = "a\n"`, which now compiles as promised (ADR-282 D12). Same failure in a user `fn f(a: i64; e: E = E::N)` and a struct literal option, both fixed and pinned. The help text itself was right; the defect was in the tier pass, not in check_exprs.nika a_view_kept.
Fixes: #2655
Tests: option_kept_literal_text (new) failed on $NIKAIA_OLD with 2x NK1106, passes on the new binary both settings; tests/compiler filters option (75), tier (5), process (13), literal (85), kept (99) green both settings (a first kept run showed 5 "settings disagree" while target/fast was rebuilt mid-run, rerun alone and whole: green); lower-std fixpoint: only text_tiers.rs and lowered.rs move; clippy -p nikaia-std --features compiler clean; cargo fmt --check clean; pre-push adr-refs red on develop, not mine (3 ADR-async-v6 citations in tests/compiler/tests/async_diamond_lends_every_read.nika, async_one_reader_lends_the_value.nika, async_task_and_main_line_both_read.nika), rest green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `let t: String = "…"` put into a variant or a struct written out in a call's option (`process::run(..; stdin: process::Input::Text(t))`) is text of its own, as NK1106's help promises, instead of NK1106 again.
Issue: broke I7: the Found named NK1106's help text and the checker's origin of an annotated literal binding as the place to look, while the cause was the text-tier walk skipping option values
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 556M, / 12G free, no new entry over 100 MB)
Reviewed: 2d7da85ee6b2414b20282477965c4e86481035bb4a38758c64f9637e62104861
Pushed: local f1b39002fac09bb04fe58cb0fe721da8909ac45b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
