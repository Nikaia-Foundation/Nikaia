Result: blocked
Files: none
Commit: none
Body: `cli::args()` does not return a list: std.contracts declares `[fn."cli::args"] signature = "(; trusted: bool = false) -> cli::Args"`, and `cli::Args` (crates/nikaia-std/src/cli.rs) is an iterator with only `nth(ref mut self, at: i64) -> String?`, `len` and `is_empty`, the contract naming `cli::args().nth(1) ?? some_default` as the intended shape; no index on `Args` is declared, so NK1245 on `args[1]` is the checker finding no type for an index on a non-list, not a walk defect; giving `Args` an index (panicking past the end, or `String?` like `nth`, or `cli::args()` returning `[String]`) is a std/language choice no ADR or Part I-III section makes, so nothing was built.
Fixes: none
Pushed: none
Tests: probes on $NIKAIA_OLD (64ded87cc): `use std::cli` + `fn main() throws { let args = cli::args(); println(args[1]) }` NK1245; `let x = args[1]; println(x)` NK1245 too; `g(args[1])` with `fn g(s: String)` NK1245; `println(cli::args()[1])` NK1245; `for a in cli::args() { println(a) }` Checked; `let args = cli::args(); println(args.nth(1) ?? "none")` NK1139 (needs `let mut`, by design of `ref mut self`)
Gate: green
Deviation: none
Found: Indexing `cli::Args` is undecided, no decision yet: `use std::cli` / `fn main() throws { let args = cli::args(); println(args[1]) }` gives `error[NK1245]: The compiler can't tell what type \`args[1]\` is.` today (also `let x = args[1]`, `g(args[1])`, `cli::args()[1]`); `cli::args()` returns `cli::Args` (std.contracts, `[fn."cli::args"]`), an iterator with `nth -> String?`, `len`, `is_empty` and no index; expected either an index on `Args` (with its type `String` and a stop past the end, or `String?`) or a refusal naming `Args` and pointing to `.nth(i) ?? default` instead of NK1245's "write the type down" help, which cannot help here; cause traced: no index entry for `cli::Args` in std.contracts
Needs: supervisor decision
Changelog: none
Issue: wrong I7: `cli::args()` returns `cli::Args`, an iterator (std.contracts `[fn."cli::args"]`), not a `List<String>`, and `let x = args[1]; println(x)` draws NK1245 as well, so the gap is not the index as a call's argument but that `Args` has no index; wrong I4a: the claim that `let x = args[1]` is checked was not read in the code; wrong I6: a governing decision is needed (an index on `Args`, or a better refusal), the issue says none is
Owner: none
Comment: none
Friction: none
Disk freed: none (nothing built)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #2747
