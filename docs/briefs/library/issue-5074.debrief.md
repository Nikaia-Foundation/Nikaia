1. **Most time:** two full `scripts/compare-perf.sh` runs of about 9 minutes each, plus one that aborted on a full disk. The second was needed because my first version put checks in every stream step and four rows rose. Reading the engine's stream driver cost the most tokens.
2. **Looked up:** how the engine places an error's line in a stream (`Stream::finished`, `Buf::excerpt`), that `ParseContext` keeps no rule stack in the fast pass, and winnow-grammar's CI steps and perf script. The brief named only `expr.rs` and `rt.rs`.
3. **Checks:** the workspace tests, edges tests, clippy, doc, orphans, UI tests, compare-perf and PR CI. Wasted: the aborted comparison, one edges run whose filter hid the result, and waiting locally for figures that the PR's CI also produces.
4. **One change:** a winnow-grammar section in the brief: its CI commands, "delete `target/debug` and `target/edges` before compare-perf", and "a new per-step check goes behind a const generic".
5. **Issue lacked:**
   - `rules-gap`: it asked for "the same message" without saying whether the `in <rule>` lines count; the fast pass cannot know the outer ones.
   - `rules-gap`: it did not say that an error made inside a `@stream` step has no access to its line, which was the largest part of the work.
6. **Traps:**
   - Fact: Core | winnow-grammar's `target/` grew to 13 GB and filled the disk, which shows up as `cc` link failures in doctests, so check `df` before reading those as defects.
   - Fact: Measuring | `compare-perf.sh` fails a row above 0.01 % in both builds, so even three instructions per stream or parse show in the `list` cases.
7. **For the next builder:**
   - Fact: winnow-grammar engine | Key files for `recover` with a closure are `winnow-grammar-rt/src/rt/recover_with.rs`, `recover_parser` in `codegen/expr.rs` and `tests/recover_value_test.rs` (PR #101, 18fbd12, 2026-12-26).
   - Fact: winnow-grammar engine | Measure with `scripts/compare-perf.sh origin/main HEAD`, 8m33s on 2026-12-26 at 18fbd12, no row higher in both builds.
   - Fact: winnow-grammar engine | `recover_value_profile` counts 259,620,705 Ir for `plain` and 258,920,763 for `value`, over 100,000 matching statements (18fbd12, 2026-12-26).
   - Fact: winnow-grammar engine | The Nikaia side can build `skipped` with `grammar::matched(input, at)` or `Span::of(at)`, and the error with `failed(e.render_excerpt_as(positions), e)`; this is read from the code, not yet built.
