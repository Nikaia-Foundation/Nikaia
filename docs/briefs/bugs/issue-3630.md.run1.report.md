Result: blocked
Files: none
Commit: none
Body: The Found is a defect of #1628's unmerged draft, not of develop. On HEAD a0359e936 (target/fast/nikaia fresh), `nikaia check --bounds` of the probe `use std::process` / `fn last(v: Vec[String]) -> i64 { let k = v.len() - 1; v[k].len() }` / `fn main() throws { let out = process::run("ls", ["-l"]); let mut a: Vec[String] = Vec(); for part in out.stdout.split("\n") { a.push(part + "") }; println(last(a)); println(last(["x", "yz"])) }` still prints `Checked` with `v[k] checked: a parameter no precondition bounds ... (ADR-prover-found-facts-v1 D11)`, and `v[v.len() - 1]` prints `checked: a parameter whose callers do not prove a bound`. ADR-prover-refusals-v1 D6 asks for NK1302 at `last(a)`. The same index inside main (`let k = a.len() - 1; a[k]`) is refused NK1302 today, and so is a constant-bounded index parameter asked at the call (tests an_index_reached_by_outside_data_is_refused_at_the_call, #1572). The missing case, a private function's index bounded by the length of a parameter list filled with outside data and asked at the call, is the work #1628 builds (commit a1ca02097: "the #1628 draft wip/issue-1628 builds it"). #1628 is open, and the wip/issue-1628 branch no longer exists locally or on origin, so this issue has no draft to fix and waits for #1628.
Fixes: none
Pushed: none
Tests: probe and variants checked with target/fast/nikaia (cargo reported it fresh at HEAD); no test run, nothing committed
Gate: green
Deviation: none
Found: none
Needs: #1628
Changelog: none
Issue: broke I5: the Found names a draft branch (wip/issue-1628) that is gone, so its probe describes unbuilt work of open #1628, not a develop defect; it should have been a comment on #1628 or held by it
Owner: none
Comment: #1628 The #3630 run (2026-12-19, HEAD a0359e936) shows `last(a)` with `fn last(v: Vec[String]) -> i64 { let k = v.len() - 1; v[k].len() }` and `a` filled from process::run is still only checked (D11), not NK1302 as ADR-prover-refusals-v1 D6 asks; wip/issue-1628 is gone, so #3630 waits on this issue
Friction: none
Disk freed: none (cache 754M, / 43G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Needs: #1628
