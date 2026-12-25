1. **What cost the most:** finding out who calls `accounted` in non-beside mode. The issue said the effect showed in NK2104 windows and `--overlaps`. Both use `accounted_beside`, so it took about 8 turns of grep (Rust callers, the `--overlaps` report, check_walks) to learn the defect shows only in Rust `it` tests. The build cycle cost about 10 minutes of waiting.
2. **What I looked up that the brief could have given:**
   - The file's real path: `compiler/order.nika`, not `tools/order.nika`.
   - That every caller a program reaches uses the beside mode, where an uncaught failure is never a reason.
   - That user programs cannot call `std::compiler`, so no `tests/compiler` test can fail before the fix.
3. **Checks run:**
   - Useful: the `it` filters, the temporary `it` probe, the 4 tests/compiler programs, lower-std plus build, fmt, clippy, pre-push.
   - Wasted: the `--overlaps` probes on plain statements (the report covers only `overlap` blocks), and the issue's probe, which was already right on develop.
4. **One change that would have saved the most:** the brief should name the callers of the function it changes (a `where.nika` line with each one's mode), and say plainly whether a Nikaia program can reach the code.
5. **What the issue lacked:**
   - `wrong I7`: it claims NK2104 windows and `--overlaps` misorder statements; both run in beside mode, and its probe already draws NK2104 on develop.
   - `wrong I5`: the path is `tools/order.nika`; the file is `compiler/order.nika`.
   - `broke I5`: To build asks for a tests/compiler `.stderr` test of a path no program reaches, and gives no probe that fails today.
6. **Traps:**
   - Fact: Core | `compiler/order.nika`'s non-beside `accounted` is reached only by Rust `it` tests (touch_sets, send, foreign_runtime); NK2104 windows, overlap branches and `--overlaps` all use `accounted_beside`.
   - Fact: Tests and the gate | `std::compiler` is refused to user programs (`std_compiler_module_refused`), so a fix in compiler code that no checker path reaches cannot get a tests/compiler test that fails before it.
