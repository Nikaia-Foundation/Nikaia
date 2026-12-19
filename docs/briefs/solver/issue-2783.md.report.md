Result: done
Files: tests/compiler/tests/a_found_minus_one_or_a_position_is_an_index_past_each_guard.nika tests/compiler/tests/a_found_minus_one_or_a_position_is_an_index_past_each_guard.bounds tests/compiler/tests/a_found_minus_one_or_a_position_is_an_index_past_each_guard.stdout
Commit: tests: a found "-1 or a position" result is an index past each guard form (pins #2783)
Body: The fact the issue asks for was built under #1757 ("bounds: a found result -1 or a position below a length ...", ADR-prover-found-facts-v1 D4, D8 and ADR-prover-walk-v1 D8): result < xs.len() with floor -1, so no disjunctive rule was needed. The new test pins the issue's own shape (list by value), the r != -1 and r > -1 guards, a for-binding result and the choice between two searches (sv_simplex 2127); all 8 indexes proved. sv_simplex mapping at be811eabc (check --bounds packages/logic/src/sv_simplex.nika): 2151 self.var_col[v] proved; 511 x.ks[at] and 1771 self.big_rows[r].ks[at] stay checked, since `at` is a position sv_big_find found in `cols` and is read on `ks` (needs a cols/ks equal-length fact of SvBigRow, not this result fact); 1672/1680/1682 rows[p], used[p] stay checked: `p` is a loop-carried local (-1 or t) of a while loop, not a call result, and a while loop does not follow such a local as a for loop does. Other -1 returners (lg_terms_cmp, lg_form_cmp, sv_cnf_not, sv_sat) are comparisons or literals, never indexed.
Fixes: #2783
Tests: nikaia test --both-settings --filter a_found_minus_one_or_a_position (2 programs) ok; pre-push green; fails-before not run: the feature landed before this run (#1757), the test only pins it
Gate: green
Deviation: none
Found: bounds walk: a while-loop local that takes only the counter's values (or keeps -1) is not followed, as a for binding's is; `let xs = [4, 5, 6]; let mut p = -1; let mut t = 0; while t < xs.len() { if xs[t] > 4 { p = t }; t += 1 }; if p < 0 { return }; println(xs[p])` (in `fn main() throws`) prints `14  xs[p]  checked: no fact bounds what it reads` under `nikaia check --bounds` on be811eabc, while the same with `for t in 0..<xs.len() { if xs[t] > 4 { p = t } }` prints `xs[p] proved` (also proved inside the loop with `(p < 0 || xs[t] < xs[p])` in the for form, checked in the while form); traced: bounding_followers (ADR-361 D13, #1516) in crates/nikaia-std/src/compiler/bounds_walk.nika is called only from bounding_for, never from bounding_while; D13 already lets a while's counter grown by 1 stand in for the turn count, so this is its while twin; sites packages/logic/src/sv_simplex.nika 1672, 1680, 1682 (rows[p], used[p])
Found: bounds walk: SvBigRow's cols and ks are not found equally long, so a position found in cols reads ks checked: packages/logic/src/sv_simplex.nika 511 `x.ks[at]` after `let at = sv_big_find(x, v); if at < 0 { return sv_big(0) }` prints `checked: no fact bounds what it reads` (be811eabc, check --bounds on the file), and 1771 `self.big_rows[r].ks[at]` prints `checked: it reads a field of a value that is not a name or a path of fields ... (#384)`; it needs a found invariant that every SvBigRow is built with cols.len() == ks.len() (ADR-prover-found-facts-v1 D4's equal-length lists through a struct's fields), cause of the missing fact unknown, no decision yet on whether D4 reaches a pub struct's two fields
Needs: none
Changelog: none
Issue: complete
Friction: the issue was filed after #1757 had already built its fact (2026-11-16 vs 2026-11-23), and a first run reported the mapping without a commit, so this run only pinned it
Disk freed: none (target/nikaia-project-tests absent; / has 51G free; no new cache entry over 100 MB)
Reviewed: c998608044f37fc3200c683d4f53328940fee9d665f97bda386f78f53bf687ee
Pushed: local 57b9f89442a7845ea23cb6ba17f7df783c05464a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
