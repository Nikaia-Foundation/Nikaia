1. **Cost:** waiting on the checks. Clippy plus pre-push ran twice, the first over 10 minutes, the second about 7, mostly the 1087 expectation programs. The two build cycles took about 5 minutes each. Reading `check_core_call_on_described` (about 800 lines) cost the most tokens.
2. **Looked up:** ADR-285 D2, D24 and D32; the `std.contracts` path (`crates/nikaia-std/std.contracts`, not `src/`); how `open_calls`, `open_wides` and `method_callees` work together; the rotation rule in Part I 7.1.
3. **Checks:** probes on old and new binaries, two cycles, filtered tests, clippy, pre-push twice.
   - Wasted: filters `wrapping` and `widening` matched no test; `fmt` on `check_core_method.nika` reflowed about 25 old blocks, which I had to undo; one `lower-std` ran on that reflowed file.
   - My first expected output had two wrong lines, so the known defect was committed with them and corrected in the next commit.
4. **One change:** let a run with several commits in one area run pre-push's `expectations` once, before the last commit. That would have saved about 7 minutes here.
5. **Issue lacked:**
   - `broke I7`: the traced cause was not run in its other forms (`u32`, `i32`, `checked_add`, `widening_mul`, a typed receiver `(s + n)`); I found those by probing.
   - `knowledge: Lowering and lower-std | A call on an open number is checked as i64's method, and the ledger entry is switched to the argument's integer type once the arguments are checked (check_core_call_on_open_self_type).`
6. **Traps:**
   - `Fact: Lowering and lower-std | An emitter branch that reads std_receivers for a number's type does nothing on an open number unless check_core_method.nika puts the call into open_wides.`
   - `Fact: Probes | Take a wrapping or widening test's expected output from a run on typed numbers; widening_mul hands back (low, high).`
7. **Next in this area (open numbers):**
   - `Fact: Open numbers | Key files are check_core_call_on.nika (the open branch), check_numbers3.nika (deciding the type), check_numbers4.nika (asks, open_numbers_in) and check_core_method.nika (open_wides).`
   - `Fact: Open numbers | A method result holding the number inside a T? or a tuple (checked_add, overflowing_add, widening_mul) still asks it for no type and draws NK1343 (2026-12-24, 147a51d1).`
   - `Fact: Open numbers | nikaia test --filter number runs 106 programs and --filter open_ runs 29, all green (2026-12-24, 147a51d1).`
