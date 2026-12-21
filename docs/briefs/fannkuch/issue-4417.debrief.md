1. **Most cost:** working out why the default x86-64 counts disagreed: 253M before against 551M after, then 58M with the fix. It came from the stale cache of `comptime` values. Second: getting aarch64 llvm-mca input out of objdump, and the probe's syntax slips (`count`, `&` on an untyped `splat`).
2. **Looked up:** how the 67.6 was measured (commit adeaedb31: `--cpu=x86-64-v3`, overflow checks off, n 10). The previous run's scratch dir with the register-flip diff. ADR-377 D10's proof forms. How `perfgate.nika` builds rows (no `--cpu`) and that `perf-aarch64` needs the ARM runner. Where the `comptime-value` cache key is built (`comptime_run.rs value_key`).
3. **Checks:** callgrind per instruction, llvm-mca x86 and aarch64, `game.nika --time`, outputs across 3 targets, the new test before and after, `--filter comptime`, clippy, pre-push. Wasted: the two default-level counts taken before the cache fix, and the `--lib comptime_run::` run (0 tests).
4. **Change:** the brief should hand over the previous run's register-flip diff and measuring setup (path, build flags), not "rebuild from the report", since that report was never written.
5. **What the issue lacked:**
   - `broke I9`: the Done when raises `perf-aarch64`, which only the ARM runner can count.
   - `broke I5`: the To build template (known-defect test) does not fit a bench rewrite; the owner's comment replaced it.
   - `knowledge: Measuring | the 67.6 "instructions a permutation" is callgrind Ir at n 10, x86-64-v3, opt 3, codegen-units 1, overflow checks off, divided by 10!.`
6. **Traps:**
   - Fact: Core | Before 4c03bedf the `~/.cache/nikaia/comptime-value` key had no architecture, so after an aarch64 cross build a plain x86-64 build used aarch64's `target::has` answer; a comment-only change does not change that key.
   - Fact: Measuring | This machine's qemu has no plugins, so an aarch64 instruction count needs the ARM runner; compare loops statically with `aarch64-linux-gnu-objdump` and llvm-mca.
7. **For the next builder in this area:**
   - Fact: Measuring | speed.nika at x86-64-v3, n 10 (2026-12-20, aa03f788): 273,779,212 Ir, 75.4 a permutation, against 67.6 for the table flip and 77.9 for C #6.
   - Fact: Measuring | `game.nika -- --time fannkuch-redux` (2026-12-20, aa03f788): speed 1275, C #6 1000, Rust #6 1391.
   - Fact: Measuring | llvm-mca cycles a flip (2026-12-20, aa03f788): sapphirerapids 3.5 (table 14.0); neoverse-v2 6.0 (table 12.0).
