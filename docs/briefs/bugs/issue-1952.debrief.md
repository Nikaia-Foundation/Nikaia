1. **Most cost:** finding the real causes. The issue said `cli::args()` is checked as a list. Before I could look in the right place I had to show that false: std.contracts types it as `cli::Args`. After that, finding where `unknown_said` hides NK1245 and finding the `as i64` strip in `emit_core_against_a_length` took most of the turns.
2. **Looked up:** `std.contracts` (`cli::Args::len -> i64`), the `is_length` cast (ADR-285 D1), `CheckFacts.std_lengths` (ADR-306 D4) and `number_shaped`. Once the cause was known, the brief could have pointed to all four.
3. **Checks:**
   - Ran: probes on HEAD and on the new binary, one build cycle, an uncached `lower-std` for the fixpoint, both tests with `--both-settings`, both tests on the old binary, fmt, clippy, pre-push and the commit dry run.
   - Wasted: the first `--bless` run, because a refused program's `.stderr` needs `--bless-stderr`. The uncached fixpoint run took long, and the plain cycle had already shown no change.
4. **One change:** builder.md should name `--bless-stderr` for refusal tests. Better, the brief should carry "verify the issue's traced cause with where.nika on `std.contracts` first".
5. **What the issue lacked:**
   - `wrong I7`: it said the checker types `cli::args()` as a list. It types it as `cli::Args`, and the real causes were the hidden NK1245 and the emitter's `usize` cast for any `len`.
   - `broke I7`: it did not try the other forms of the cause. A user type's `len -> i64` and `fs::Metadata::len` failed the same way.
   - `knowledge: Lowering | the emitter appends `as i64` to every `.len()`, and `emit_core_against_a_length` strips it; the checker's `std_lengths` tells which lengths are `usize``.
6. **Traps:**
   - Fact: Core | `nikaia test --bless` does not write a refused program's `.stderr`; pass `--bless-stderr`.
   - Fact: Lowering | `emit_core_against_a_length` may cast a counter to `usize` only for a `len` in `CheckFacts.std_lengths`; a user type's `len` returns `i64` already.
   - Fact: Core | an untyped `let i = 0` counts as a "said" name for `unknown_said`, so it can stop NK1245 from being reported on an expression that contains it.
7. Fact: none
