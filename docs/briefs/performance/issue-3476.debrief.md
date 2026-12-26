1. **Most turns:** the runtime refusal "an argument of process::run that the program may read as an option" in the real `game.nika` run, about 10 turns. The dry-run tests cannot show it, because `nikaia` is empty there. I found the cause in the NK1308 warnings of the build, not by bisecting. Next were the Rust entry headers (wrapping, a `///` that my generator matched as `//`) and the rewrite of `game.nika`.
2. **Looked up:**
   - which published entries are safe, and their numbers and seconds;
   - the dash style in `bench-history`'s chart (safe dashed, unsafe solid);
   - NK1167: a struct field default cannot own a `String`;
   - `is_operand` refuses a leading `/` (ADR-raw-sinks-1 D18).
3. **Checks run:** the dry-run tsv, the `bench_*` tests with `--both-settings`, the page test against the old tool (failed there, as it should), one full `game.nika` run (about 25 min), `pre-push`, and `commit.nika`. Wasted: the first full run, which died on the taint error after its builds, and one `nikaia check` that I hoped would refresh the k-nucleotide ledger.
4. **Change to the brief:** for any harness that passes the toolchain path to `process::run`, say "run it for real on one problem (`-- n-body`) before the full run".
5. **What the issue lacked:**
   - `knowledge: Core | a struct returned by a function takes every argument's taint, so a field of it passed as a process::run argument can carry an absolute path that is_operand refuses at run time`
   - `rules-gap`: the issue did not name which published entries are safe; that took research.
   - `complete` otherwise.
6. **Traps:**
   - `Fact: Core | a process::run argument from outside that starts with "/" (an absolute path) is refused at run time by is_operand (ADR-raw-sinks-1 D18); NK1308 "reaches the start of an argument" warns of it at build.`
   - `Fact: Core | nikaia fmt expands long array literals one item per line, so fmt on an untouched file can produce a large diff.`
7. **For the next builder in this area:**
   - `Fact: Benchmarks Game | files: benches/game/game.nika (rows, --tsv, --rust-from), tools/bench-history.nika (chart and tables), tests/compiler/tests/bench_history_page.nika and bench_game_tsv.nika; measure command: NIKAIA=$PWD/target/fast/nikaia target/fast/nikaia run benches/game/game.nika [-- PROBLEM]`
   - `Fact: Benchmarks Game | 2026-12-08, run of commit b78aa57e, Nikaia 0.0.1685, x86-64-v3, safe / unsafe ratios: n-body 0.91 / 1.27; spectral-norm 0.49 / 0.80; fannkuch-redux 0.48 / 1.13; binary-trees 3.34 / 3.34; fasta 0.45 / 0.62; k-nucleotide 0.92 / 0.92; reverse-complement 1.06 / 4.20; json small / large / deep unsafe row 1.11 / 0.60 / 0.48`
