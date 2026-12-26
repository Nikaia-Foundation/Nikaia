Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: WALK_VERSION 59.2: the `part` rule proves more than develop's 59.1
Body: Two commits. e7ee72a1: the red step, `args[put]` in `rules_at_call` (725e69a022) is now `args.get(put) ?? return`. This one: develop and 725e69a022 had both taken 59.1 for different walks, so `walk-version` was red against origin/develop.
Part: #5520
Pushed: local 1b248f507c5d5f2a1ac69fb096a0ae94e7e8ad03
Tests: unproved --check current (compiler index 965); 2 a_field_of_a_lists_elements tests ok; clippy clean; pre-push green (expectations 1250, area-tests bounds_ prover_), push-mode walk-version green
Gate: green
Deviation: none
Found: a `??` that jumps over a list's `first()`/`last()`, passed straight as an argument, is NK1343 (rustc: mismatched types, the lowering writes `&match ..`); `get(0)` works and so does binding it with `let` first; expected: prints 3; program: `struct W { name: String }` / `fn read(w: ref W) -> i64 { return w.name.bytes.len() }` / `fn go(ws: ref Vec[W]) { let n = read(ws.first() ?? return)` newline `println(f"{n}") catch {} }` / `fn main() { let mut a = String()` newline `a.push_str("abc")` newline `go([W { name: a }]) }`, run by `nikaia run scripts/probe.nika -- --file F.nika`; cause suspected in check_core_method.nika / check_core_ops.nika (`first`/`last` go to `list_ends`, `get` to `std_gets`)
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 714830ad64ab05f94138a75477bb560764495f4b2f5fe8e56fe79ecd188a8f98
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
