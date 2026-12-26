1. **What cost the most:** finding out how a fmt test is written. Comments in the existing test files hint at a "repo guard", and I followed those for a few turns. The real model was `async_parse_fmt_formats_every_form.nika`, which runs `nikaia fmt` on a scratch file through `process::run` with `env::current_exe()`. The build and lower-std cycle was cheap.
2. **What I looked up:** where the formatter lives (`compiler/fmt.nika`, `reshape`), ADR-337 D1 for the break rule, and how a fmt test is built. The brief could have named all three.
3. **Checks:** I ran the probe on `$NIKAIA_OLD`, the lower-std cycle, the new test (fails on the old binary, `--both-settings` on the new), the `fmt_` filter, `it fmt::`, and pre-push. All of them earned their place. The `fmt --check` diff over five directories was only partly useful: it compares which files would change, not how they change.
4. **One change:** an issue filed against `nikaia fmt` should name `crates/nikaia-std/src/compiler/fmt.nika` and the scratch-file test pattern. A facts line would do it.
5. **Issue judgement:**
   - `broke I5`: the Found gave no expected output and no ADR line (ADR-337 D1 allows a break before any operator, so the expected shape had to be argued).
   - `knowledge: Probes | a fmt defect is probed with \`nikaia fmt\` on a scratch copy, and \`fmt\` with \`--check\` lists the files that would change`.
   - Otherwise complete. The "cause unknown" in the Found was honest, and the cause turned out to be `reshape`'s operator-first order.
6. **Traps for the next builder:**
   - Fact: Core | a `nikaia fmt` test runs `fmt` on a scratch file through `process::run(env::current_exe())`, so it fails on `$NIKAIA_OLD` when run with that binary (pattern: `async_parse_fmt_formats_every_form.nika`).
   - Fact: Lowering and lower-std | the formatter is `compiler/fmt.nika`. A change there needs the full lower-std cycle but changes no other lowered file, and the two lower-std runs are seconds when nothing else changed.
7. **For the next builder in this area (formatter, a new topic):**
   - Fact: Formatter | where an over-long line is cut is decided in `reshape` (`fmt.nika`): commas, then the loosest top-level operator (`fmt_loosest`/`fmt_operators`), then a block or list group, then a call chain. Since 10a332f2 (2026-11-30) an operator inside a closed `if`/`while`/`for`/`match` head is skipped (`fmt_closed_head`).
   - Fact: Formatter | `nikaia fmt --check tests/compiler scripts packages guide examples` named 1668 files on both 12ea0c76a and 10a332f2 (2026-11-30). Use it as a no-regression check on which files change, not on how they change.
