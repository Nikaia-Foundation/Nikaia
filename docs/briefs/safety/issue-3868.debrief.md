1. **Most turns and time:** the 10-minute build cycles, three in all. Two of them were only for fixes I found after the first build: the hole-use gap and the `Expr::Variable` callee. Getting the test program to type-check also took several rounds. It needed `String` annotations and `.ok`, has no `extern "C"`, `raw::alloc` returns an optional, `raw::free` takes one argument, and the ledger is at `src/nikaia.contracts` with headers written `[fn."name"]`.
2. **Looked up:** which ledger lines mean what (`locks = "?"` is may; a missing `touches` is everything). How `CheckMethodCalls` feeds `locks_infer` and `touches_infer`. Where `nikaia lower` writes the ledger. That a plain call's callee is `Expr::Variable`. How to write a function returning a view (`-> ref Array[i64]`). That the buffer plan in `buffers.nika` decides where the inserted put lands.
3. **Checks:**
   - Useful: the old-binary probes (they confirmed the gaps for items 3 and 4), the `--filter` groups (pointer, raw_, extern, lock, touch, ledger, unsafe, view), the `it` modules, clippy, `cargo fmt`, pre-push.
   - Wasted: the first bless of the refusal test. It wrote a garbage `.stdout`, because uses inside f-string holes were not seen. Also the bless runs on new tests with no expectation file, which wrote nothing.
4. **One change:** builder.md should say that `--bless` writes nothing for a new test until an empty `NAME.stdout` or `NAME.stderr` exists. It should also say to use `let n = …` before putting an `unsafe` read in an f-string hole when probing refusals.
5. **What the issue lacked:**
   - `rules-gap`: item 2 gave no probe showing where the inserted put lands, and no file name (`buffers.nika` `late_puts`). It was not buildable without changing the buffer plan.
   - `knowledge: Lowering | view_changes cannot see the emit-time buffer plan, so a check that depends on where __keep.put lands needs buffers.nika's decision exposed.`
   - `knowledge: Core | nikaia lower <file> in a package writes the ledger beside the file (src/nikaia.contracts), with headers written [fn."name"].`
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test --bless writes nothing for a new test without one; first create an empty NAME.stdout or NAME.stderr.`
   - `Fact: Core | A plain string holding a program with a one-line { expr } block draws warning NK1111; write such blocks over several statements.`
   - `Fact: Lowering | A call to a plain function has func Expr::Variable, not Expr::Path; match both.`
7. **Same work area:**
   - `Fact: Ledger and bounds proofs | locks and touches fail-closed: CheckMethodCalls.unchecked_pointer (check_function.nika) is read in locks.nika outside_a_task and touch.nika touches_infer; std.contracts gives raw pointer read/write/offset/cast touches = [] (2026-12-15, 2a9f05e4).`
   - `Fact: Ledger and bounds proofs | test of the ledger columns: tests/compiler/tests/memory_nobody_checks_touches_everything_and_may_lock.nika (2026-12-15, 2a9f05e4).`
