Result: blocked
Body: nothing built. `F::result` and the bound `Fn` are not in this lane's tree: they are 4f3e77f8a7 (Part of #4654) and b28ebe1750 (finishes #4654), which are only on `origin/queue/http` and `origin/drive-backup/http`, neither an ancestor of HEAD 4f0b21dad5 nor of `origin/develop` db97a4f627 (`git merge-base --is-ancestor`). Once they are here, the places to look first (suspected, read only, not traced) are `check_core_expr_shape_element` in `check_core_expr.nika` (knows only `Struct` + `fields` and `Enum` + `variants` on a bound parameter) and `unrolls_here` in `emit_misc.nika` (takes a path of exactly two segments, `F::result::fields` has three).
Pushed: none
Tests: the Found's probe with `$NIKAIA_OLD` (HEAD 4f0b21dad5) `check`: `struct P { x: i64 }` / `fn make() -> P { P { x: 1 } }` / `fn run[F: Fn](f: F) throws { for p in F::result::fields { println(p.name) } }` / `fn main() throws { run(make) }` gives NK1135 "There's no trait called `Fn`", not the NK1245 of the issue: it stops before `F::result` is reached.
Gate: green
Deviation: none
Found: none
Needs: #4654 (open; its fix waits on `queue/http`) landed on `develop` and merged into this lane, or this issue run on the http lane, whose queue already holds it
Changelog: none
Issue: rules-gap: the issue extends a form that only its origin's unlanded commits add, and has no `Needs #4654` line, so the driver started it on a lane without them; an issue filed from a `Found:` should name its origin as a dependency while that origin's commit is not on `develop`
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
Needs: #4654
