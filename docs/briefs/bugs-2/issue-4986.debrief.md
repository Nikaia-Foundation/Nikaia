1. **Cost:** the build and `lower-std` cycles, about six, two of them past the 10-minute foreground limit. One was lost to an `if`/`else` text lowering defect. The late checks (unproved, warnings) then forced one more full cycle.
2. **Looked up:** the open-number machinery (`check_numbers3/4/5.nika`, `check_flow.nika`), how `let`, `??`, `match` arms and `null` tests use it, and ADR-285 D24-D26. The brief named only `check_core_call_on.nika`.
3. **Checks:** about 135 probe programs, filtered tests, the cargo `it` filter, clippy, unproved, pre-push, and the `lower-std` fixpoint. Wasted: the first clippy, unproved and pre-push round, repeated after small edits. Piping tests through `tail` lost the name of a test that failed once in six runs.
4. **One change:** `builder.md` should say to run `scripts/warnings.nika` and `scripts/unproved.nika -- --check` right after the first build that passes the probes, before clippy and the long tests.
5. **Issue lacked:**
   - `rules-gap`: the low half of `widening_mul` has the unsigned twin type, so which type a use of that half asks of the number was left open; I chose signed where it fits.
   - `knowledge: Lowering and lower-std | A number's uses are followed by open_numbers_in, number_shaped and open_tuple_of in check_numbers4.nika, and decided in check_numbers3.nika.`
6. **Traps:**
   - `Fact: Core | Write test output to a file and grep it, never pipe it through tail, or the name of a test that fails once is lost.`
   - `Fact: Lowering and lower-std | nikaia fmt re-indents old broken if heads; git diff -w of the file applied to HEAD's copy with git apply --ignore-whitespace drops most of that noise.`
   - `Fact: Lowering and lower-std | New + and - in the compiler's .nika count as unproved overflow sites too, not only indexes.`
7. **Next builder:**
   - `Fact: Open numbers | Key files: check_core_call_on.nika (open_answers), check_numbers4.nika (following uses), check_numbers3.nika (deciding types, low_halves_asked), check_core_flow.nika (match arms).`
   - `Fact: Open numbers | nikaia test --filter number in tests/compiler runs 124 programs (2026-12-25, 8bd840c4).`
   - `Fact: Open numbers | Still failing on 2026-12-25 (8bd840c4): xs.first() ?? y, [n, null], a lambda whose value is a T?, and a program's own trait method on an untyped number.`
