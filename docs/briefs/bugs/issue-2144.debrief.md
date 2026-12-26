1. **Most turns and time:** the cycle was one 7-minute build plus `lower-std`. After it, about 10 turns went on the chained-multiplication mistype (`a * n * n` typed `u32`), which was already there before my change and lies outside #2144. I traced it into `check_core_ops_same` and then filed it as a Found. Smaller costs: my first probes used the wrong syntax (`var` and 2-space indents instead of `let mut` and tabs).
2. **What I had to look up:**
   - The checker-fact pattern: `CheckFacts` fields keyed by `at.start`, read by the emitter.
   - Where the binary and compound emitters live (`emit_core_binary`, the assignment emitter in `emit_stmt.nika`).
   - `compared_views` for lent operands.
   - That `.stops` and `.stdout` can sit side by side.
   - That a `nikaia_std::` path compiles inside `nikaia-std` itself.

   The brief could have named the two emitter functions and `check_core_ops_outcome`.
3. **Checks run:** both lowerings and the build, the issue probe, a probe of each shape, the 2 new tests (new binary and `$NIKAIA_OLD`), 2 neighbouring tests, fmt, clippy, pre-push and the commit dry run. Wasted: the 3 probes behind the off-issue mistypes, which only produced Found lines. Also, I judged the fixpoint by file timestamps, not by a second compare.
4. **One change to builder.md:** a "probe syntax" line: `let mut`, tab indents, `use std::time`, `fn main() throws`. My first probe matrix failed to parse.
5. **What the issue lacked:**
   - `knowledge: Lowering | std's own runtime (runtime/lowered/time_spans.rs, supervisor.rs) re-lowers through any emitter change to operators, so those files join the commit.`
   - `rules-gap`: the issue did not name the emitter sites for the binary and compound forms. Its cause line (core's `Duration::sub` is not `#[track_caller]`) was right.
6. **Traps for the next builder:**
   - `Fact: Core | A change to how the emitter writes an operator also rewrites crates/nikaia-std/src/runtime/lowered/*.rs and supervisor.rs at lower-std; they are your output, not another agent's.`
   - `Fact: Lowering | A runtime call that must keep the Nikaia line is a #[track_caller] fn reached via a checker fact set at at.start and read in emit_core_binary / the assignment emitter (compound forms take &mut place).`
   - `Fact: Core | Library operator results are typed by check_core_ops_same, which gives Unknown for unequal sides and the left type for equal ones; the ledger records no result type.`
7. `Fact: none`
