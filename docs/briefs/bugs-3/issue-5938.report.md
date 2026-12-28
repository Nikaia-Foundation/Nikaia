Result: done
Tests: the known defect `a_match_hands_a_lent_argument_what_its_arm_bound` failed on the old compiler (NK1343), passes now and was moved into `tests/` by `nikaia test --known`; 119 neighbouring programs in `tests/compiler` with `--both-settings`: 119 passed, 0 failed; about 90 probe programs on the old and new binary: none that worked before fails now
Gate: green
Deviation: `nikaia fmt` also reindented a few unrelated lines in `check_core_flow.nika` and `check_core_stmt.nika`, which are in the commit; `Fixes #5938` stands in the commit body, not in its subject; #5934 was not compared, because its text was not in the prompt
Found: a field handed out of a type with `impl Drop` is accepted and ends in NK1343: `println(match mkq(3) { null => own(), q => q.name })` with `mkq(n: i64) -> Q?` and `impl Drop for Q` gives "cannot move out of type `Q`, which implements the `Drop` trait"
Found: an element of an arm's own list ends in NK1343: `let x = match mkpo(3) { null => own(), p => p.items[0] }` with `mkpo(n: i64) -> P?` and `items: Vec[String]`
Found: an element of a block's own list ends in NK1343: `println(if c { own() } else { let e = mkp()` newline `e.items[0] })`
Found: text from a list's `get` beside a new text ends in NK1343: `let ps = [own()]`, `println(match ps.get(0) { null => own(), p => p })` gives "the trait bound `&&nikaia_std::block::Text: IntoEither` is not satisfied"
Found: an optional field of an element matched inside the arm ends in NK1343: `let ps = [mkp()]`, `println(match ps.get(0) { null => own(), p => match p.opt { null => own(), d => d } })` with `opt: String?` gives "cannot move out of `p.opt` as enum variant `Some` which is behind a shared reference"
Needs: none
Changelog: A `match` or `if` given as an argument can now hand on a value that one of its arms bound itself, such as `println(match find(3) { null => "none", d => d })`, instead of ending in an internal compiler error.
Issue: rules-gap, the issue asks to compare with #5934, but a builder has no access to GitHub and that text was not inlined
Owner: none
Comment: #5934, `509f9cbe60` hands on values that an arm's or block's own name holds instead of lending them; run its probe again on that commit, since #5938 calls it possibly the same defect
Friction: the first version of the fix ignored names that are references below and cost a second lowering and build cycle of about 10 minutes; a probe over `ps.get(0)` and a lent parameter's enum before the first build would have shown it
Pushed: local 509f9cbe6011ea7687b100cedae8f52a52165afc
Commit: A value an arm's own name holds is handed on to a lent argument, not lent past the arm
Files: tests/compiler/tests/known/a_match_hands_a_lent_argument_what_its_arm_bound.nika tests/compiler/tests/known/a_match_hands_a_lent_argument_what_its_arm_bound.stdout crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs tests/compiler/tests/a_match_hands_a_lent_argument_what_its_arm_bound.nika tests/compiler/tests/a_match_hands_a_lent_argument_what_its_arm_bound.stdout
Fixes: #5938

> The `match` that hands on text made in its subject (#5938) now works, and the fix is committed locally as `509f9cbe60` with `Fixes #5938`. `println(match mk(3) { null => "none", d => d })` prints the text instead of ending in NK1343.
> 
> **Cause:** a name bound by an arm, or by a `let` inside a block arm, was lent to the argument although it ends with the arm.
> 
> **What works now:**
> - Such a value is handed on instead of lent. This covers the whole name, a field of it (`p => p.name`), enum payloads, tuples, lists, guards, nested `match` and `if`, and names bound in a block.
> - Arms over `ps.get(0)`, over an enum held by a lent parameter, or using a `let` over one of these are still lent. My first version broke those, so the compiler now records which names are references underneath.
> 
> **How I checked it:**
> - The known defect (committed first as `8ee5211346`) failed on the old compiler. It passes now and was moved into `tests/` by `nikaia test --known`.
> - I ran about 90 small programs on the old and new compiler. None that worked before fails now.
> - 119 existing tests around this code pass at both pool settings.
> - Clippy and the pre-push checks are green, including its 1422 expectation tests.
> 
> **Beyond the issue:** `nikaia fmt` also reindented a few unrelated lines in `check_core_flow.nika` and `check_core_stmt.nika`; they are in the commit. No Rust was written by hand.
> 
> **Not done:** I could not compare this with #5934, because its text was not in my prompt.
> 
> **Also broken, before this change too** (I did not look for the causes). `own()` returns a `String`, `mkq(n)` a `Q?`, `mkp()` a `P` and `mkpo(n)` a `P?`. `P` has `name: String`, `opt: String?` and `items: Vec[String]`. All of these end in NK1343:
> - **A field handed out of a type with `impl Drop`:** `println(match mkq(3) { null => own(), q => q.name })`, where `Q` has a `drop`. The same happens in a `let`, and with `if c { own() } else { q.name }`.
> - **An element of an arm's or block's own list:**
>   - `let x = match mkpo(3) { null => own(), p => p.items[0] }`
>   - `println(if c { own() } else { let e = mkp()  e.items[0] })`, with the `let` on its own line
> - **Text from a list's `get` beside a new text:** with `let ps = [own()]`, `println(match ps.get(0) { null => own(), p => p })`.
> - **An optional field of an element, matched inside the arm:** with `let ps = [mkp()]`, `println(match ps.get(0) { null => own(), p => match p.opt { null => own(), d => d } })`.
