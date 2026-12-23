Result: done
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs
Commit: check: a `let` that is a view of its arms does not copy a lent parameter out of one
Body: Two fixes met in a merge: #4393 marks a lent parameter that copies to be copied out beside a value of its own, #4427 then lends the made arm and makes the binding the view, so `if f { *p } else { &Inner::B }` was NK1343. The `let` rule takes its leaves back out of the copy list.
Gate: green
Reviewed: c1f2451a59c3aad6de131c336370c6b28f0a21174801cfda8b8de9882ba19381
Pushed: local 70b7fe7d1e1765cb4dff52c76ede5e43e82b51f2
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
