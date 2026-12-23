1. **Cost:** three tries at the new test. The first was refused (NK2105 and NK1154: a list mixing `String` and views). The second had its constant arguments folded away by LLVM. After that, the background run of the crate check, build and pre-push.
2. **Looked up:** that b3cdc0610 had already fixed the defect (it showed in the first `git log`), and an existing test that reads `objdump` to copy the pattern from (`a_failing_call_that_succeeds_touches_no_stack.nika`).
3. **Checks:** the five `hint_here` programs at both settings, the fails-before run on a HEAD copy with the fix reverted, `check-unsafe-crates.sh`, clippy on `register-hint` only, fmt, the build and pre-push. Wasted: one `check-unsafe-crates.sh` run, repeated because I had piped it into `tail` and lost its exit status; and the first fails-before run, on a test that did not compile yet.
4. **One change:** before queueing a filed `Found:`, the driver looks in `git log` for later commits to the file the Found names, and says in the brief "probably fixed by <sha>, pin it".
5. **Issue:**
   - `broke I13`: it was queued without recording that b3cdc0610 had already fixed it on this lane. My report calls this `wrong I13`; `broke` is the right word.
   - `knowledge: Probes | A test that counts instructions in a built program can follow a_failing_call_that_succeeds_touches_no_stack.nika, which builds a package and reads objdump.`
6. **Traps:**
   - `Fact: Probes | A test that reads a function's assembly passes it operands from a loop, not constants: LLVM folds constant arguments into an @inline(never) function, and the instruction under test disappears.`
   - `Fact: Probes | Count a function against a twin without the feature, and print an error when either count is 0, or a wrong symbol pattern passes as "0 more".`
   - `Fact: Core | A check piped into tail reports tail's exit status: write it to a log and read $? before showing the end.`
7. **Work area:**
   - `Fact: Code generation hints | hint::here lives in crates/unsafe/register-hint/src/lib.rs (the asm! and register classes), crates/nikaia-std/src/hint.rs (its safe face) and check_simd.nika / check_core_call.nika (NK1420).`
   - `Fact: Code generation hints | A float hint adds 0 instructions with xmm_reg and 1 with reg, for f32 and f64 (x86-64, 2026-12-23, run of #4672, test hint_here_of_a_float_costs_no_instruction); aarch64's vreg was not measured in that run.`
