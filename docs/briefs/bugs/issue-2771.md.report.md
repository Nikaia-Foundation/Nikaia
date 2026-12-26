Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/list_literal_sorted_by_a_named_fn_owns_its_text.nika tests/compiler/tests/list_literal_sorted_by_a_named_fn_owns_its_text.stdout
Commit: A list handed by element to a named fn whose tuple parameter holds String builds its text
Body: Traced: text_tiers.nika `method_kinds` walked a named fn argument (`t.sort_by_key(first)`) only as a name, so nothing tied the list's elements to `first`'s parameter; `first` is lowered `&(i64, String, i64)`, the literal list `Vec<(i64, &'static str, i64)>`, rustc refused (NK1343). New `elements_by_name` (with `list_walked_by`, through iter/into_iter/filter/rev/skip/take/step_by): a program fn of one parameter whose text sits inside a tuple or list, handed by name to a method of a declared list, demotes the list's text to its own (`demote_inside`), as a direct call `first(t[0])` already does. A plain `String` parameter is lent as `&str` and left alone. A two-way `link` was tried first: it made `first` take `(i64, &'static str, i64)` by value, and the emitter passed `first` bare to `sort_by_key` (rustc: expected `fn(&T)`), so demoting was kept. Probe: the issue's program printed NK1343 on HEAD's binary, prints `2 1` now (ADR-282: a correct program the checker accepts must build).
Fixes: #2771
Tests: new list_literal_sorted_by_a_named_fn_owns_its_text (sort_by_key, binary_search_by_key, iter().map(named fn)) failed on $NIKAIA_OLD with three NK1343, green --both-settings; filters sort_by_key (2), std_method_named_fn (1), tuple (79), tier (5) green both settings; lower-std fixpoint stable (lowered md5 same after rebuild); cargo check/clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: the closure form of #2771's shape is refused by the checker: `fn first(site: (int, String, int)) -> int sync { return site.0 }` + `fn main() throws { let mut t: Vec[(int, String, int)] = [(5, "a", 1), (2, "b", 3)]; t.sort_by_key(fn(s) { first(s) }); println(f"{t.len()}") }` gives NK1102 "`first` expects `site` to be a `(i64, String, i64)` whose parts are their own, but you're passing a `(i64, String, i64)` whose parts are views", on HEAD and with this fix; `let v: Vec[int] = t.iter().map(fn(s) { first(s) }).collect()` gives the same; it should print `2` as the named form `t.sort_by_key(first)` now does (and as `for s in t { first(s) }` does); suspected text_tiers.nika: a lambda's parameter is not tied to the list it walks (`mapped` binds kinds only, `elements_by_name` covers named fns), check: the refusal's raising site via `scripts/where.nika`, then whether a closure param bound to a list element gets a declared position
Needs: none
Changelog: A list of text literals handed element by element to a named function whose tuple parameter holds `String` (`t.sort_by_key(first)`, `t.iter().map(first)`) now builds; it was an internal error (NK1343).
Issue: complete
Friction: none
Disk freed: none (cache target/nikaia-project-tests kept; disk 12G free of 252G)
Reviewed: 505d25a82c242fedfbc162a502ffe60de2ff90fa673b350202ae86788ab5a240
Pushed: local a20bcda22aa665c1366c77acf17a6210c3eee22d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
