1. **Most cost.** Reading the whole AST in `ast.nika` (Item, Stmt, Expr, the patterns, the grammar patterns) so the walker would cover every node. The context ran out partway, and after the summary I had to dig the issue text back out of the transcript JSONL, because the brief file only frames the issue and does not hold it.
2. **Looked up.**
   - ADR-321 D4 and D8, to decide where pruning may go: after the shipped-ledger check, or the D8 test changes.
   - The order of steps in `comptime_computed`.
   - How the host adapters look in `comptime_run.rs`.
   - The text API: no `rfind` or `[a..]` cuts, no `chars()`; `split("::").last()` and `.scalars` instead.
   - The wrapper-`rustc` test pattern in `a_cached_comptime_asks_no_toolchain`.
3. **Checks.**
   - Ran: the known-defect test on the unfixed binary (`asked rustc: 2`); the cycle; the `--filter` runs for comptime, build_time and dependency; clippy; fmt; pre-push.
   - Wasted: a plain `nikaia check` of `comptime_tree.nika`, which timed out and found nothing that `lower-std` didn't. Also one re-run, because I removed "1 other error" from the `.stderr` by hand instead of using `--bless`, which kept a trailing blank line.
   - Not measured: no compiler-package `comptime` exists yet, so the 9.3 MB bundle was never re-measured after pruning.
4. **One change.** Inline the issue text into the brief file itself, so it survives a context summary.
5. **Issue judgement.**
   - `rules-gap`: the issue never said that pruning interacts with D8 (the shipped-ledger refusal of an uncalled function) or which existing tests pin a whole-unit sub-program (`comptime_default_beside_refused_stream`).
   - `broke I7`: the cause was unmarked; it held, shown by the wrapper-`rustc` probe.
6. Fact: Core | A text in compiler `.nika` takes no `rfind`, `[a..]` or `chars()`: write `(s.split("::").last() ?? "").clone()` and `for c in s.scalars`.
   Fact: Core | To re-record a `.stderr`, use `nikaia test --filter NAME --bless` from `tests/compiler`; a hand edit misses the trailing blank line the runner expects.
   Fact: Lowering | `let mut x = ""` is a view; a `String` field set from it needs `let mut x: String = ""` (NK1106).
7. Fact: Build-time values | `comptime_tree.nika` `comptime_reach_kept` prunes each unit after `comptime_shipped_disagreement` and before `host.derived`; the bundle key (`comptime_bundle.nika` `comptime_bundle_run`) is the digest of the pruned lowered text (b04f17b0, 2026-12-13).
   Fact: Build-time values | `host.value_key` still prints every file whole, so an unrelated edit misses the value cache but hits the bundle cache (no `rustc` run); the test `a_comptime_is_not_rebuilt_for_an_edit_it_does_not_reach` counts the `rustc` starts with a wrapper on `PATH` (b04f17b0, 2026-12-13).
