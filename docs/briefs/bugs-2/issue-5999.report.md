Result: done
Tests: the new test `fmt_breaks_an_else_if_head_outside_its_brackets` failed on the old binary as a known defect; after the fix `nikaia test --known` passed it and moved it into `tests/`. `nikaia test --both-settings --filter fmt` gave 19 passed, 0 failed (run before that move). I formatted a copy of the repository's `.nika` files with the old and the new binary; formatting the changed files a second time changed nothing.
Gate: green (pre-push with 1397 expectation tests, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all`)
Deviation: I also fixed the block after a line that closes a bracket of the head midway (`|| b) {`), which was indented too deep, because it comes from the same handling of an earlier line's brackets; I extended the known-defect test for it after its first commit, and that added part was not run on the old binary by itself.
Found: `nikaia fmt` leaves a bracketed group over 100 columns on one line when it holds only operators; formatting `scripts/tokenspeed.nika` gives `&& (path.starts_with("crates/nikaia-compiler/src/") || path.contains("/compiler/") || path.contains("/tools/") || path.starts_with("packages/logic/src/"))`
Found: `nikaia fmt` keeps a break made earlier inside a head's brackets, so files the old formatter cut stay cut; `bounds_derived.nika` keeps `} else if (everywhere.calls[text]?.len()` followed by `?? 0) == 0 && !everywhere.taken.contains_key(text) {`
Needs: none
Changelog: `nikaia fmt` breaks a long line that starts with a closing bracket, as `} else if (a || b) && c {`, before the operators outside its brackets, and indents the block of a broken head one level.
Issue: complete
Owner: none
Comment: #4992, the commit "fmt: a line that closes an earlier bracket is broken outside its own brackets" (Fixes #5999) puts the block of a broken `else if` head, and of a head line like `|| b) {`, one level below its statement; run this issue's probe on it first, since it may be fixed.
Comment: #3790, the same commit changes how `nikaia fmt` breaks and indents `else if` heads; I did not see this issue's text, so run its probe on that commit first.
Comment: #5781, the same commit changes how `nikaia fmt` breaks and indents `else if` heads; I did not see this issue's text, so run its probe on that commit first.
Comment: #5972, the same commit changes how `nikaia fmt` breaks and indents `else if` heads; I did not see this issue's text, so run its probe on that commit first.
Comment: #4100, `nikaia fmt` writes about 110 files differently since that commit (first draft against the old binary: 116 files, 2026-12-27), so the reformat should use a binary that holds it.
Friction: a second build cycle, because the too-deep block after `|| b) {` showed only when I formatted the whole repository with the first build.
Pushed: local b6809b6d5997c2b809c81d64d8d8e8b862056a7f
Commit: fmt: a line that closes an earlier bracket is broken outside its own brackets
Files: tests/compiler/tests/known/fmt_breaks_an_else_if_head_outside_its_brackets.nika tests/compiler/tests/known/fmt_breaks_an_else_if_head_outside_its_brackets.stdout crates/nikaia-compiler/src/fmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/fmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/fmt_breaks_an_else_if_head_outside_its_brackets.nika tests/compiler/tests/fmt_breaks_an_else_if_head_outside_its_brackets.stdout
Fixes: #5999

> `nikaia fmt` now breaks the issue's line before the `&&`s, keeps `(name == "first" || name == "last")` whole, and puts the branch one level below the statement. The fix is committed locally with `Fixes #5999` ("fmt: a line that closes an earlier bracket is broken outside its own brackets"). Its known-defect test went in first as its own commit.
> 
> ```
> } else if (name == "first" || name == "last")
>   && args.len() == 0
>   && facts.gets.contains(on_node) {
>   return 2
> } else {
> ```
> 
> **Cause:** `fmt_shape` in `fmt.nika` counted the leading `}` as depth -1. The inside of the next bracket then looked like it was outside any bracket, so the line was cut there. The `else if` was also not recognised as a head, which put the branch too deep.
> 
> **What else changes:**
> - Long `else if` heads without brackets, which were left over 100 columns, are now broken.
> - Lines such as `).dir(p).env("A", "b")` no longer break inside a call's arguments.
> - I also fixed one thing the issue does not ask for: a branch after a line like `|| b) {`, which closes a bracket partway, was too deep as well.
> 
> **How I checked it:**
> - The new test failed on the old compiler, passes now, and was moved into `tests/` by `nikaia test --known`.
> - All 19 `fmt` tests pass at both settings, clippy is clean, and pre-push is green, including its 1397 expectation tests.
> - I formatted a copy of every `.nika` file in the repository with the old and the new binary. The differences I read were improvements, apart from the over-long group described below. Formatting the changed files again changed nothing.
> 
> **For the supervisor:**
> - `nikaia.proofs` lost 51 entries. A clean `HEAD` keeps them; they belonged to the counter I removed.
> - About 110 files now format differently, roughly half of them compiler sources. I did not reformat them, since #4100 covers that.
> - #3790, #4992, #5781 and #5972 look related, but their text was not in my brief. Run their probes on this commit before building them.
> 
> **Still open in the formatter:**
> - **Over-long groups:** a bracketed group that is itself over 100 columns and holds only operators stays on one line. In `scripts/tokenspeed.nika`, `&& (path.starts_with("crates/nikaia-compiler/src/") || path.contains("/compiler/") || …)` was cut before, badly, and is now left long.
> - **Hand-broken heads:** a head already broken inside its brackets keeps that break, for example `(everywhere.calls[text]?.len()` followed by `?? 0) == 0 && … {`. Only its branch is now indented correctly.
