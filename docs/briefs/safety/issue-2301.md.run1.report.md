Result: blocked
Files: none
Commit: none
Body: Dependency #2300 is closed (std::path::is_component and is_below, fs::Root::join and path commit, Fixes #2300). Probe run on target/fast/nikaia built from HEAD ec0d49b74 before any edit: the target shape the issue prescribes, `f"{tmp.path()}/p.nika"`, is refused, so neither the tool nor the moves can produce code that compiles. Nothing committed.
Pushed: none
Tests: probe only (scripts/probe.nika --file, HEAD binary); no test written or run, nothing changed
Gate: green
Deviation: none
Found: `Root::path` returns `fs::Path?` (runtime/paths.nika root_path, null for Anywhere), so the issue's form is refused: `use std::fs` `use std::process` `fn main() throws { let tmp = fs::scratch(); fs::write("p.txt", tmp, "hi"); let r = process::run("cat", [f"{tmp.path()}/p.txt"]); println(r.stdout) }` gives NK1102 "A hole of this `f"…"` is `fs::Path?`, which may be `null`". ADR-raw-sinks-1 D12 says `Root::path(root)` gives the directory's name as text for an argument; D12 does not say whether a scratch root's path must be optional, and every test would otherwise have to write a fallback. Expected: the D12 form compiles for the root `fs::scratch()` returns. no decision yet (choices: `fs::scratch()` returns a type whose path is not optional, `Root::path` returns `Path`, or the tests write a fallback), traced to root_path in crates/nikaia-std/src/runtime/paths.nika
Found: The ADR-raw-sinks-1 D12 spelling `fs::Root::path(tmp)` is refused: `use std::fs` `use std::process` `fn main() throws { let tmp = fs::scratch(); let r = process::run("cat", [f"{fs::Root::path(tmp)}/p.txt"]) }` gives NK1101 "`fs::Root::path` takes 0 arguments, but you passed 1" (and then NK1102 on the hole). Expected: it is accepted like `tmp.path()`, since D12 writes it this way. Suspected: the method declared for the emit_core_calls mapping (fs::Root::join/path to root_join/root_path) only as a method, not as a path call; settled by checking how `fs::Root::join(tmp, "d")` is received
Found: An f-string with a `fs::Path` hole is typed `fs::Path`, not `String`: `use std::fs` `use std::process` `fn main() throws { let tmp = fs::scratch(); let dir = tmp.path() ?? ""; let arg = f"{dir}/p.txt"; let r = process::run("echo", [arg]); println(r.stdout) }` gives NK1102 "`process::run` expects `args` to be `Vec[String]`, but you're passing `Vec[fs::Path]`". Expected: an `f"…"` is text (Part I, f-strings), so `arg` is `String`. cause unknown (the f-string's type in the checker, suspected to take the type of its first hole)
Needs: supervisor decision on what `Root::path` gives for the root `fs::scratch()` returns, so that `f"{tmp.path()}/p.nika"` compiles (issue #2301's target shape)
Changelog: none
Issue: wrong I5: the target shape `f"{tmp.path()}/p.nika"` was not run on the #2300 build; it is refused with NK1102 because `Root::path` returns `fs::Path?`
Owner: none
Comment: #2300 `Root::path` returns `fs::Path?`, so `f"{fs::scratch().path()}/x"` draws NK1102 and `fs::Root::path(root)` (D12's spelling) draws NK1101; #2301's migration is blocked on this.
Friction: none
Disk freed: none; target/nikaia-project-tests 837M, / 21G free of 252G (48% used); no cache entries created by this run
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #2326, #2327, #2328
