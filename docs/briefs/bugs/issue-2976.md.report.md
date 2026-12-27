Result: done
Files: crates/nikaia-std/src/compiler/fmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/fmt.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/fmt_keeps_a_broken_heads_block_at_its_level.nika tests/compiler/tests/fmt_keeps_a_broken_heads_block_at_its_level.stdout
Commit: fmt: a head broken at an operator keeps its block at the statement's level
Body: Cause traced: FmtPrinter.emit (fmt.nika) pushed a `{` frame at the line's indent + 1, so a `{` on a continuation line (indent_of's inner + 1) put the block's lines two levels below the statement and its `}` one level below it. Now emit tracks whether the statement has an `if`/`while`/`for`/`match` head at bracket depth 0 (FmtPrinter.head), and a head's `{` at depth 0 on a continuation line opens a frame at the statement's level + 1 (grammar bodies are left alone). The issue's probe now formats to `\tif a && b` / `\t\t|| c && !d {` / `\t\tprintln("x")` / `\t}`, as the supervisor's decision asks (ADR-337 D1). fmt.nika was formatted with the new rule (three old-shape blocks moved). About 1064 lines in 171 of the repository's `.nika` files (143 of them under crates/nikaia-std/src) still have the old shape; the next `nikaia fmt` of such a file moves them. They were left out of this commit, which would otherwise touch about 150 files in a shared checkout.
Fixes: #2976
Tests: new tests/compiler/tests/fmt_keeps_a_broken_heads_block_at_its_level (an `if` and a `while` head; failed on $NIKAIA_OLD 85d29bb92, which put the body at three tabs and `}` at two, and passes with --both-settings on the fixed build); all 15 `fmt` tests in tests/compiler pass, including fmt_holds_over_* (formatting twice changes nothing); lower-std fixpoint stable; cargo fmt, cargo clippy --all-targets -D warnings and pre-push (expectations: 859 tests) green
Gate: green
Deviation: none
Found: nikaia fmt leaves a `} else if` head over 100 columns unbroken: `fn main() throws {\n    let first_condition_holds = true\n    let second_condition_holds = false\n    if second_condition_holds {\n        println("no")\n    } else if first_condition_holds && second_condition_holds || first_condition_holds && !second_condition_holds && first_condition_holds {\n        println("z")\n    }\n}` keeps the `} else if ...{` line at 107 columns, but ADR-337 D1 breaks lines at 100 columns (a plain `if` of the same length is broken before `||`); suspected: fmt_shape (fmt.nika) gives every token after the leading `}` depth -1, so fmt_closed_head and fmt_loosest, which look only at depth 0, find no operator (check: print shape.depth for that line); nikaia fmt with target/fast/nikaia built from 85d29bb92 plus this fix, run on a file with no manifest
Needs: none
Changelog: Fixed: `nikaia fmt` puts the block of an `if`, `while`, `for` or `match` head it breaks at an operator one level below the statement, with its `}` at the statement's level (#2976).
Issue: complete
Friction: none
Disk freed: none (test cache 1.7G, 7.2G free on /, no new entry over 100 MB)
Reviewed: e243ad58ba00aa1425a8b1a2672edb86a2e4d8247ce1b08b74716591481580a3
Pushed: local 074fd901032a094834482c87f1af9c9d689633d3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
