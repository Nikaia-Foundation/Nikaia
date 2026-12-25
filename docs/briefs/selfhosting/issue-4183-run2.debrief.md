1. **Cost.** Most of the time went on the `throws.rs` translation. I wrote it twice, because my context ran out mid-batch. The checker accepted it, then rustc refused the lowered code (NK1343). Tracing three separate lowering causes cost about 25 turns, and I then backed the whole translation out. Clearing two pre-push failures that were already red cost another 4 turns.
2. **Looked up.**
   - The `ref` texts rule (ADR-views-v5 D15): a `comptime String` is "still" text, so next to owned text it makes a `Vec` mixed and needs `.clone()`.
   - In a lowered file, a lambda is written `fn(x) { return … }`; `|x|` does not parse.
   - The crate-level clippy allow list for `crates/nikaia` is in `crates/nikaia/src/lib.rs`.
   - A Rust callee needs an `[fn."emit::…"]` entry in `crate.contracts`.
   - `git rm` stages the deletion, which `commit.nika` refuses.
3. **Checks.**
   - Useful: `nikaia check` (fast when cached), `lower-std` fixpoint, the fast build, clippy, the filtered `it` tests (162 passed), `--lib contracts::`, pre-push and the commit dry run.
   - Wasted: the cargo build on the throws batch, which was backed out, and two of the scratch probes (one for the `.clone()` literal refusal, one for `fn main` lacking `throws`).
4. **Change to the brief.** Order item 1 file by file, smallest first. Name `throws.rs`, `panics.rs` and `InferHost` as the risky ones, with a probe of their shapes to run on the old binary before translating. That would have shown the defects before any build.
5. **What the issue lacked.**
   - `broke I5`: no probe of the shapes the move needs (tuple lambda over `keys()`, `map_or(&empty, …)`, an `if` choosing a view).
   - `rules-gap`: no estimate of which files hold Rust-only plumbing (OnceLock, RefCell, `in_parallel`, the Box/Deref Baton).
   - `knowledge: Lowering | a crates/nikaia lowered file draws clippy lints that the compiler crate allows at crate level; add them to crates/nikaia/src/lib.rs's #![allow].`
6. **Traps.**
   - `Fact: Lowering | m.keys().map(fn((k, _)) { return k }) over tuple keys lowers without num::value and rustc refuses it; a Vec iter of the same tuples works.`
   - `Fact: Lowering | let x = if c { list[i].field } else { local.field } lowers as a move out of a shared reference (NK1343).`
   - `Fact: Core | pre-push runs all of tests/compiler; on 2026-12-20 at 2a800628a, let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it were already red.`
7. **Next builder in this area.**
   - `Fact: Self-hosting crates/nikaia | moved column adapters go in crates/nikaia/src/ledger_columns.nika; Rust callees are declared in crates/nikaia/contracts/crate.contracts (2026-12-20, 08289893).`
   - `Fact: Self-hosting crates/nikaia | nikaia check crates/nikaia/src/ledger_columns.nika takes about 3 min cold and under 1 s cached (2026-12-20, 08289893).`
