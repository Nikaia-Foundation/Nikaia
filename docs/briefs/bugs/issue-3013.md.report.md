Result: done
Files: crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/emit_state.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs crates/nikaia-std/src/compiler/lowered/emit_state.rs tests/compiler/tests/held_option_argument.nika tests/compiler/tests/held_option_argument.stdout
Commit: Bind the option made for a call before it where the result views that parameter
Body: Probe `fn second[T](a: T, b: T) -> T { return b }` `fn made() -> String { return "hi" }` `fn main() throws { let x: String? = null; let g = second(x, made()); println(f"{g ?? "none"}") }` drew NK1343 "temporary value dropped while borrowed" on develop df582fa53 (also `let s: String = "hi"; let b = first(s, null)`); Part I 2.3 says it prints hi. Cause traced: the lowering wrote `second(&x, &Some(__nikaia_held_0))` and `first(&Some(s.clone()), &None)`; emit_core_hold_viewed_arguments (emit_core_reads.nika) held a made argument but not the option that emit_core_args wraps around it, and never held a place copied into such an option. Now an argument lent to a `T?` parameter the result views, inside an option made for the call, is bound whole first (`let __nikaia_held_0 = Some(made());`, `Some(s.clone())`) and recorded in the new EmitWalk.held_options; emit_core_args lends it as `&__nikaia_held_N` without wrapping again. Prints hi / ho now.
Fixes: #3013
Tests: new tests/compiler/tests/held_option_argument (both settings) passes, fails before on $NIKAIA_OLD with two NK1343; nikaia test --both-settings --filter nullable 31, held 16, option 88, argument 47 all pass; lower-std fixpoint stable (lowered diff identical after second build); cargo clippy --all-targets -D warnings clean; cargo fmt no change; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An argument put into an option for a call whose result views it (`second(x, made())` at `T`, `T?`) is bound before the call, so the result no longer views a temporary (NK1343).
Issue: complete
Friction: scripts/probe.nika --file refuses a scratchpad path ("not a relative path below the working directory"), while the facts say probes live in the scratchpad; ran the binary from the scratchpad directly instead
Disk freed: none (target/nikaia-project-tests 2.7G, / 9.0G free, no new cache entry over 100 MB)
Reviewed: 7417d75738c902301e9b22a2ceb2505601c035be2f9f375118ddfc24eaff91af
Pushed: local 94719a29686214d9848e7aabeab5113c6e3adfae
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
