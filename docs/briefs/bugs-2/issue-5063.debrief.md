1. **Cost:** waiting on builds. I ran three full build cycles and stopped a fourth because `nikaia fmt` had reindented old code. Two pre-push runs of about 7 to 10 minutes each came on top, plus one cut off at 590 s.
2. **Looked up:** which emitter functions write a `match`/`for` head, and how a `catch` breaks out (`emit_call_fails`, `emit_catch_nests_a_failure`). I also had to learn that Nikaia itself refuses a bare literal in `if`/`match` heads, so probes need brackets; my first probe matrix was wasted on that and on a bad helper method.
3. **Checks:** `lower-std`, build, clippy, fmt, warnings, unproved, `it -- emit`, filtered `nikaia test`, pre-push. Wasted: the foreground pre-push, and the broad `with_` filter (233 tests, mostly unrelated). `with_` and `assert` were not rerun after the last commit.
4. **One change:** builder.md should say to run `pre-push.nika` in the background when compiler sources are staged, and to take only your own hunks after `fmt` before starting a cycle.
5. **Issue lacked:**
   - `wrong I7`: the refused `match` is the one `?.` writes (`emit_core_safe_method`), not the head of the `??`.
   - `broke I7`: the cause's other forms (jumping `??`, `if`, `while`, `for`, `match`, struct `==`) were not probed or named.
   - `knowledge: Probes | A struct literal in an if, while, for or match head must be in brackets in Nikaia too, so a probe writes if (S { k: 1 }.k == 1).`
6. **Traps:**
   - `Fact: Lowering and lower-std | emit_core_postfix_base, emit_core_nested and emit_core_head bracket a struct literal, so new code that writes a match or for head uses emit_core_head, not emit_expr.`
   - `Fact: Lowering and lower-std | A new kind of failing call must be known to emit_call_fails, or a catch around it opens no labelled block and rustc reports mismatched types.`
   - `Fact: Core | Never pkill -f by a command name in the shared checkout, since it can end another session's lower-std; stop your own run by its PID.`
   - `Fact: Core | pre-push.nika with staged compiler sources runs 1297 expectation tests and can pass the 10-minute foreground limit, so run it in the background (2026-12-27, run of issue-5063).`
7. `Fact: none`
