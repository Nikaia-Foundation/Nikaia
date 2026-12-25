1. Nothing was costly, about 10 tool rounds and no build. The most went into two things: finding which declarations accept a `///`, and finding the exact words of a refusal the shipped compiler cannot give yet.
2. I looked up D19 and ADR-307 D4 in full, the `docs?` places in `parser_grammar.nika`, the wording in `parse_errors.nika` (`what_was_expected`), and the README of `tests/known/`.
3. Checks:
   - Useful: `nikaia grammars` and `check` on about 25 small probes, `nikaia test --known --filter`, `check-adr-refs.nika`, and the commit dry run.
   - Little use: the `specification` example (only prose changed) and `pre-push.nika`, which mostly skipped and repeated the ADR check.
   - Not run: the build, clippy and `cargo fmt`, since no code changed.
4. For a text-only issue, the brief should say "no build, `lower-std` or clippy; run `check-adr-refs.nika` and staged `pre-push.nika`". It still lists the full code cycle.
5. My report says `Issue: complete`, which was too generous:
   - `wrong I6`: the ruling to refuse a `///` that "no item, field or variant follows", read with Part I's item list, would refuse one before `comptime`, `impl`, `use`, `test`, `grammar` or `extern`. Both grammars accept those, and our sources use most of them. I kept them as ordinary comments, a choice the supervisor should confirm.
   - `broke I5`: the expected refusal was not written out. I took it from `@a` in place of `/// doc`, so the `.stderr` is inferred, not output seen for the probe itself.
   - `rules-gap`: no rule says which issue a known defect names when its fix belongs to another issue. I named #557.
6. Traps:
   - Fact: Probes | `nikaia grammars FILE` compares the Rust and Nikaia grammars on one file, but prints a refusal only the Nikaia one makes in raw form, not in the words a user will see.
   - Fact: Core | A known defect's first line names the issue whose fix will move it into `tests/`, not the one that filed it, or `Fixes #N` closes an issue a known defect still names.
7. For the next builder in this area:
   - Fact: Nikaia grammar switch (#557) | Key files are `parser_grammar.nika` (rules), `parser_compare.nika` (comparison) and `parse_errors.nika` (refusal words); the check is `nikaia grammars FILE`.
   - Fact: Nikaia grammar switch (#557) | Only the Nikaia grammar refuses a `///` before a parameter, before a `rule` in a grammar block, between an `@` attribute and its item, before a statement, or at the end of a file or struct body (probes of 2026-12-24, run of #4978).
