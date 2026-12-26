1. **Most cost.** Finding out `lower-std` had no way to print warnings, then building `--findings` (Nikaia report plus Rust plumbing) and running a full lower-std cycle. Next came the NK1343 split-fallback defect that blocked the script. Reviewing the sample was cheap once I read each site's line with `sed`.
2. **Looked up.** Where warnings are dropped (`sysroot::bounds_tools`, `CheckSeverity`), and what `NIKAIA_LOWER_TIMES` measures (wall time only). Also the widening syntax (`as i64`), and that `nikaia test` filters with `--filter`, not a positional name.
3. **Checks.**
   - Ran: lower-std cycle and fixpoint, fast build, `nikaia test --both-settings --filter`, each fix test against the old binary, `sysroot::` unit tests, clippy, fmt, pre-push.
   - Wasted: one `nikaia test NAME` call (clap refusal), and one `nikaia fmt --check` pass that flagged whole-file indentation that was already there.
   - Earlier, a single-file `nikaia check` of a compiler file took over 5 minutes, which I couldn't afford.
4. **Change.** Builder.md should give the test filter (`--filter NAME`) and say that `nikaia fmt --check` on compiler files shows existing tab/space differences, so judge fmt with pre-push on what is staged.
5. **What the issue lacked.**
   - wrong I3: it assumed `lower-std` prints the checker's warnings; it drops them, and a flag had to be built.
   - rules-gap: the issue offers only "correct / false alarm / unsure", nothing for a migration notice that is wrong by design. 9 of NK1111's 12 sites landed there.
   - knowledge: Core | `NIKAIA_LOWER_TIMES=1` gives wall time per lower-std phase, per ledger pass and per file check+emit, with no instruction counts and no split by checker analysis.
6. **Traps.**
   - Fact: Core | `nikaia test --project tests/compiler` takes `--filter NAME` (repeatable), not a positional test name.
   - Fact: Syntax gaps | widen with `x as i64`; `i64::from(x)` draws NK1245, whatever the facts file says.
   - Fact: Core | `nikaia fmt --check` on a compiler `.nika` names files whose existing indentation differs; trust `scripts/pre-push.nika` on what is staged.
   - Fact: Lowering | a warning inside a `match` bound by a `let` carries the `let`'s span, so its line can be several lines above the real site.
