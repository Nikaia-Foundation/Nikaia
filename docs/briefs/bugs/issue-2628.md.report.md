Result: done
Files: crates/nikaia-std/src/compiler/check_numbers3.nika crates/nikaia-std/src/compiler/lowered/check_numbers3.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/open_number_cast_wide_literal.nika tests/compiler/tests/open_number_cast_wide_literal.stdout
Commit: An open integer weighs the literals an operation over it meets when it picks i32 or i64
Body: `numbers_typed_by_their_uses` (check_numbers3.nika) picked `i32` for an open number from what it is given and shifted only, so `x = (x * 1103515245 + 12345) % 2147483648` left `x` an `i32`; without a cast no type was written and rustc's default hid it, with `as i64` (`open_number_cast` sets `typed`) `let mut x: i32` and `2147483648i32` reached rustc (NK1343). Now a literal in a statement that gives it a number (`written`) that does not fit `i32` makes it `i64` (Part I 2.4). The issue's probe prints 28 (was NK1343 exit 101).
Fixes: #2628
Tests: open_number_cast_wide_literal failed on $NIKAIA_OLD (NK1343 literal out of range for i32), passes now; `nikaia test --both-settings --project tests/compiler --filter number` 48 passed; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: A literal too big for an i32 operand's type in an operation is not refused at check time and reaches rustc: `let x: i32 = 5` / `println(f"{x % 2147483648}")` gives NK1343 exit 101 ("mismatched types"/literal out of range), and the same with an open `x` that a use decides as i32 (`let mut x = 2559` / `for _ in cli::args() { x = (x * 1103515245 + 12345) % 2147483648 }` / `let mut v: Vec[i32] = []` / `v.push(x % 100)` gives NK1343 "literal `2147483648i32` does not fit"); Part I 2.4 asks NK1116 at check time, rustc should never refuse it; cause suspected: no check of an operand literal against the other operand's integer type exists (grep integer_fits in check_*.nika: only given/let values, map keys and comptime are checked), for the decided case `numbers_typed_by_their_uses` in check_numbers3.nika checks `given`/`derived` but not the literals in `written`
Needs: none
Changelog: An open integer whose operation meets a literal beyond i32 (`x % 2147483648`) is an i64 also where an `as` cast settles it; it no longer stops at rustc (NK1343).
Issue: wrong I7: `open_number_cast` setting `typed` only makes the type written; the cause is that the chosen type ignored the literals of the statements giving the number (`written`), which also mattered without the cast (rustc defaulted it then)
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 377M, disk 13G free, no new entry over 100 MB)
Reviewed: a20c839243938b9608baa9ca05d1f28f2a28317dbda00656f6add1563ff96729
Pushed: local 1539c82fc53f6388a1fcefae64dcce2ba8b4b62c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
