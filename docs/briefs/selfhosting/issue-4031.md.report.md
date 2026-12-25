Result: done
Files: crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/throw_a_clone_of_an_element_into_a_sum.nika tests/compiler/tests/throw_a_clone_of_an_element_into_a_sum.stdout
Commit: Emitter: a thrown value no path or literal names goes into a sum channel in its envelope
Body: The sum branch of `emit_core_throw` asked only the syntactic `error_type` (path, call, struct literal) whether the thrown value is a package error; for `errs[0].clone()`, `self.errors[0].clone()` or a local `e` it got null and wrote `.into()` on the bare struct, but the generated sum has `From<Thrown<GErr>>` only. It now falls back to the checker's `facts.thrown_types` (#3478) and wraps the value in `error::throwing(..)`. Also fixes `let e = GErr {..}; throw e` and `let e = error; throw e` in a sum channel, which failed in rustc the same way.
Fixes: #4031
Tests: new throw_a_clone_of_an_element_into_a_sum (both settings) passes, fails on $NIKAIA_OLD with NK1343; issue probe prints err; winnow-grammar 831e1c2 `nikaia run -- check examples/recursion.grammar` prints the README's `=== 0` / indirect left recursion error; lower-std fixpoint clean; clippy, cargo fmt, pre-push
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `throw` of a value no path or literal names (`errs[0].clone()`, a local) in a function that also fails with `io::IoError` no longer fails in rustc (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: `nikaia fmt` at 2a0637d88 (and two older bins) rewrites every compiler `.nika` (continuation-indented `if` bodies after a broken condition: emit_core_flow.nika 551 lines, emit_core_calls.nika 714), contradicting the Core fact that all are in fmt's style; I kept HEAD's layout and committed only my hunk
Disk freed: none (project-tests cache 579M, 46G free; scratch winnow-grammar clone deleted)
Reviewed: 052d97fd1aa67604091179d0e5bb4600f9bcd7333ec314518e21f14d71c779bf
Pushed: local ee8f5dc0d04b05cde21c1d52a789e39295fab757
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
