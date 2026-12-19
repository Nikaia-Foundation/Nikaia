Result: blocked
Files: none
Commit: none
Body: Nothing committed. The 2026-12-06 decision says a ledger `ensures` that can name `self` proves examples/http/src/main.nika:430, but it cannot. `size <= buffer.len()` only bounds `buffer.len() - size` to [0, 2^60), because ADR-prover-walk-v1 D11 bounds a length only below 2^60, and 2^60 * 1000 is outside ±2^62. Test probe (target/fast/nikaia, HEAD 5f479a33b), `nikaia check --bounds b.nika`: `fn g(v: Vec[i64], s: i64) -> i64 { assert(4 <= s); assert(s <= v.len()); let d = (v.len() - s) * 1000; return d }` with `fn main() throws { let v: Vec[i64] = [1, 2, 3, 4, 5]; println(g(v, 4)) }` prints `4  (v.len() - s) * 1000  checked: a parameter whose callers do not prove a bound (ADR-prover-found-facts-v1 D11)`. So building the `self` form leaves :430 checked, and the Done when cannot hold. What does prove the shape is the loop guard `buffer.len() < end`, where `end = size + asked.length()` and `asked.length() <= body_cap`, plus a bound on `body_cap`. A probe with `assert(cap <= 1099511627776)` at the top, `if length > cap { return 0 }`, `let end = s + length` and `if v.len() < end { d = (v.len() - s) * 1000 }` prints `11  (v.len() - s) * 1000  proved`. That route is the example-side `assert` precondition on `body_cap`, which the decision did not choose. `body_cap` is a settings parameter with default 1048576 on `serve`/`answer`/`request`.
Fixes: none
Pushed: none
Tests: none run besides the probes; `nikaia check --bounds src/main.nika` in examples/http at HEAD 5f479a33b still shows :412 `size + asked.length()` and :430 `(buffer.len() - size) * 1000` checked (:430 `buffer.len() - size` is proved)
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: is :430 proved by an `assert(body_cap <= N)` (N at most about 2^52) at the top of `request` in examples/http/src/main.nika, the guard route the prover already proves? Or does it stay checked by design under ADR-prover-walk-v1 D11, since a length below 2^60 times 1000 leaves ±2^62? A ledger `ensures` that names `self` does not prove it.
Changelog: none
Issue: wrong I8a: the decision's proposed fact `size <= buffer.len()` was not checked against the form that would say it: as an `assert`, `(v.len() - s) * 1000` stays checked because ADR-prover-walk-v1 D11 bounds lengths only below 2^60
Owner: none
Comment: #1828 Builder run 2026-12-12 at HEAD 5f479a33b: an `ensures` naming `self` (`size <= buffer.len()`) cannot prove :430. ADR-prover-walk-v1 D11 bounds a length only below 2^60, and 2^60 * 1000 is outside ±2^62. Test probe with that fact as an `assert`: `(v.len() - s) * 1000` stays checked. What proves it is the loop guard `buffer.len() < end` with `asked.length() <= body_cap`, plus `assert(body_cap <= 2^40)` at the top of `request` (probe: proved). Needs a supervisor decision between that example change and closing :430 as by design under D11.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, / 7.5G free of 252G
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #3616
