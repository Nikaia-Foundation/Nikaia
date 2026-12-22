1. **Most cost:** before the summary, finding where each analysis actually runs. Handles and lints have no single pass; they run inside the per-expression walk. After that, the dependency-cut question took long: I prototyped strongly connected components in Python to find the 88 % cycle. The native `lower-std --findings` timing took about 4 minutes of waiting.
2. **Looked up:** where the checker walk lives (`check_walked.nika` and `check/host.rs`), and that `@inline(never)` lowers to `#[inline(never)]`. Also how lowered symbols demangle (`nikaia_std::compiler::<file>_lowered::<fn>`), that `scripts/` has no `tools/` sibling, and that `.chars()` is `.scalars`.
3. **Checks:** `check` on the script, the new test (both settings), the lower-std/build cycle, nm for the symbols, clippy on nikaia-std, fmt and pre-push, and one small callgrind run. Wasted: running `nikaia check` on a package file natively (about 6 min, unused). The NK1302 detour took about 3 turns, ending in a Found and the map rewrite.
4. **Brief change:** state up front that the package's files form one dependency cycle (88 %). Item 4 could then have been flagged as a decision before the run, not found during it.
5. **What the issue lacked:**
   - `broke I7`: "cut by dependency" assumes closed cuts exist, and no probe backed that.
   - `knowledge: Core | handles (ADR-312) and the lints run inside the per-expression type walk, so they have no single entry point to time.`
   - `rules-gap`: the issue did not say how long the full callgrind run takes (hours), so it set no smaller measure target.
6. Facts:
   - Fact: Lowering | `@inline(never)` on a `.nika` compiler function lowers to `#[inline(never)]`, and callgrind names it `nikaia_std::compiler::<file>_lowered::<fn>`, or `<...::CheckState>::<method>` for a method.
   - Fact: Ledger and bounds proofs | NK1302 does not accept a guard `0 <= i && i < v.len()` when `i` is a `mut` assigned in a loop; on an immutable `let` it does (2026-11-21, f03819a5e).
7. Facts:
   - Fact: Checker cost | `nikaia run scripts/analysis_cost.nika [-- --read FILE --lines N]` prints instructions per checker analysis; the counted functions are in its `analyses()`.
   - Fact: Checker cost | `nikaia check scripts/analysis_scale.nika` (179 lines): walk 123,846,900 Ir; proofs 35.4 %, views 21.2 %, outside data 8.2 %, rest 35.0 % (2026-11-21, a429f38e).
   - Fact: Checker cost | native `lower-std --findings`: 3 min 52.9 s wall, 6 min 22.4 s user (2026-11-21, f03819a5e); the whole package under callgrind exceeds a 2 h run.
   - Fact: Checker cost | 213 of 271 package files (180,437 of about 205,000 lines, 88 %) form one dependency cycle, so 25/50/75 % cuts closed under dependencies do not exist (2026-11-21, f03819a5e).
