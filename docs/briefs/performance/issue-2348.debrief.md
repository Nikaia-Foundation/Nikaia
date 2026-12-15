1. **What cost the most:** soundness across the package's files. The first build placed boxes in the compiler's own code (`view_of_type`, `shape_through`), because a file's private functions are called from other files. Then I skipped the scan when `here_at` was -1, but that is also how `lower-std` checks a file, so the bad placements came back. Each wrong guess cost a full lower-std/build/lower-std cycle, five in all.
2. **What I looked up:**
   - How `lower-std` builds `beside` and `here_at`, in `sysroot.rs`.
   - Whether D13's `places` reads my facts: harvesting is false in `check_for_the_ledger`.
   - How `.sharing` files are recorded.
   - How `game.nika` builds a benchmark.
   - That `benches/taskblock` is Rust only.
3. **Checks run:**
   - lower-std cycles and fixpoint builds.
   - `--sharing` probes and the 11 project tests with `--both-settings`.
   - Old-binary fails-before check.
   - Callgrind on binary-trees.
   - Ledger diff, fmt, clippy, pre-push, the commit dry run.
   - Wasted: two cycles, the per-file version and the `here_at < 0` skip. One check of how many files the pass sees would have prevented both.
4. **One change:** tell a whole-program pass in the compiler's `.nika` how files are checked: under `lower-std` each file gets the package beside it, `here_at` -1; under a project check it gets `here_at >= 0`. Then the first design is right.
5. **What the issue lacked:**
   - `broke I3`: no word that a file's private functions are called from other files of the package. I found it by placing compiler boxes.
   - `wrong I8`: the *Measure* line names benches/taskblock, which is Rust only and no nikaia change can move.
   - `knowledge: Lowering | under lower-std check_tools_file passes the package without the file itself (here_at -1), so here_at < 0 does not mean the file is alone`.
   - `knowledge: Core | a .sharing test file is the output of nikaia check --sharing on that file, without the "Checked" line`.
6. **Traps:**
   - `Fact: Lowering | a pass over the file's private functions must also scan world.beside, or lower-std places compiler boxes that leave in another file; after any cycle, check git status of lowered/ for compiler files you did not expect to change.`
   - `Fact: Core | tests in tests/compiler/tests are checked with tests/compiler/src beside them, so a check that conservatively matches names can be decided by a local of the same name in src.`
