1. Ownership slips in the new `.nika`: three `check` rounds on `index.nika`, then small fixes in the tests. One test-generator run failed because it picked the wrong TOML block of the ADR.
2. The `ref String` parameter form, that `const` does not parse, that `cli::Args` has no `skip`, ADR-398's escaping on standard error, and that no semver order existed in `packages/` or `scripts/`.
3. Ran: `nikaia check` and `fmt`, the three tests (blessed twice, then `--both-settings`), `warnings.nika`, `pre-push.nika`. Wasted: the first bless, since the build note and the grammar's trace then had to come out. No cargo build, clippy or `lower-std`: no compiler source changed.
4. In the brief: say that a tool's test filters `note: ` lines from standard error and prints only a parse error's first line.
5. What the issue lacked:
   - `rules-gap`: item 4's test runs the tool, but no command for adding a version was named (built as `add FILE ENTRY`).
   - `rules-gap`: "major line" is undefined for 0.x versions, and whether a removed version counts as a yanked one was not said.
   - `knowledge: Packages | No semver parser or order exists in std or packages; tools/registry/src/index.nika holds one (Semver, impl Ord).`
6. Traps:
   - `Fact: Core | A String parameter that a body puts in a tuple, as in text.split_once("+") ?? (text, ""), is kept, so callers get NK2105 or NK2106; declaring it ref String fixed it.`
   - `Fact: Core | eprintln escapes the line breaks of untrusted text (ADR-398), so an error quoting a file or argument prints a literal \n; print it line by line.`
   - `Fact: Core | A top-level const does not parse ("Didn't expect const here"), and cli::args() has no skip: push its items into a Vec with a for.`
   - `Fact: Packages | nikaia run of a package that depends on packages/toml prints a "[build] is ignored" note on standard error, which a test must filter.`
7. For the registry area:
   - `Fact: Registry | tools/registry/src/index.nika holds index_read, index_write, index_check and index_add, and src/main.nika the commands format and add (0cfc5780, 2026-12-25, local commit).`
   - `Fact: Registry | In tests/compiler, nikaia test --filter registry_index_ runs the three tests, 22 s wall on the first run (2026-12-25, before 0cfc5780).`
   - `Fact: Registry | Hash, commit and name are read as plain text until #5377; registry_index_refuses_each_malformed_file.stdout records the leaked "i == N" guards and needs re-recording when that message is fixed.`
