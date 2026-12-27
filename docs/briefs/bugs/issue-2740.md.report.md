Result: done
Files: crates/nikaia-std/src/compiler/fmt.nika crates/nikaia-std/src/compiler/lowered/fmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/fmt_breaks_a_block_before_a_condition.nika tests/compiler/tests/fmt_breaks_a_block_before_a_condition.stdout
Commit: fmt: break a block, not the condition of a head whose block closes on the line
Body: Reproduced on HEAD 12ea0c76a: `return if order < 0 { Ordering::Less } else if order > 0 { Ordering::Greater } else { Ordering::Equal }` (106 columns) came out as `return if order` / `< 0 { ... } else if order` / `> 0 { ... }`. Cause traced: `reshape` in fmt.nika cut a line over 100 columns before its loosest operator outside any bracket (`fmt_loosest`/`fmt_operators`) before it tried breaking a block, and the `<`/`>` in the `if` heads count as top-level operators. Fix: new `fmt_closed_head` finds the first `if`/`while`/`for`/`match` outside any bracket whose `{` closes on the same line; operators from there on are no longer cut, so the block is broken (`... else {` / `Ordering::Equal` / `}`). A head whose block opens at the line end (`if a && b {`) is cut before its operator as before (it::fmt `a_long_condition...` green); calls-chain gate unchanged. `fmt --check` over tests/compiler, scripts, packages, guide, examples names the same 1668 files on old and new binary.
Fixes: #2740
Tests: new tests/compiler/tests/fmt_breaks_a_block_before_a_condition (if-chain and a `while` head, idempotence, program runs) failed on $NIKAIA_OLD (12ea0c76a) and is green with --both-settings; `nikaia test --filter fmt_` 5 passed both settings; `cargo test -p nikaia --test it -- fmt::` 18 passed; lower-std old and new binary clean, fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: nikaia fmt indents the block of a head it breaks at an operator one level too deep, with its `}` there too: `fn main() throws {\n    let first_condition_holds = true\n    let second_condition_holds = false\n    if first_condition_holds && second_condition_holds || first_condition_holds && !second_condition_holds {\n        println("x")\n    }\n    println("y")\n}` formats to `\tif first_condition_holds && second_condition_holds` / `\t\t|| first_condition_holds && !second_condition_holds {` / `\t\t\tprintln("x")` / `\t\t}` (body three tabs, `}` two tabs, not at the `if`'s level); the program still prints x y; ADR-337 D1 says nothing of where a broken head's block goes, so the expected shape (body at two tabs and `}` at one, like a broken call's `)`) needs no decision yet beyond that; suspected `indent_of`/`print` in crates/nikaia-std/src/compiler/fmt.nika keeping the continuation's extra level for the block (check: trace the frame `inner` pushed for the `{` of a continued line); nikaia fmt on HEAD 12ea0c76a, a file with no manifest
Needs: none
Changelog: nikaia fmt breaks the block of an `if`, `while`, `for` or `match` whose block closes on the same over-long line, instead of splitting its condition between an operand and its operator.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G, / 15G free, no new entry over 100 MB)
Reviewed: d294d759d2ac36267fe0e663a55324e89c03254adce3857636f62badf7b6c902
Pushed: local 10a332f2fe4e63129017d987d26977c04f8c44ce
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
