1. **Most cost:** little overall. Three small things took turns: finding a binary from before the fix (none was left in `target/bins`), one failed test run because `cat` drops the newline (`print` had to become `println`), and a second commit dry run after I had to take commit hashes out of `Body:`.
2. **Looked up:** the commit that fixed it ("A name bound to a literal … call's option is text of its own", under #2655), found with `git log -400 --grep=NK1106`. I also searched tests for the option name `stdout:` that `Stream::File` goes with. The driver could have handed over the first: a `git log -S`/`--grep` search on the Found's NK code before filing.
3. **Checks run:** both of the Found's probes (`check` and `run`), a `Stream::File` probe, the new test with `--both-settings` (twice), `nikaia fmt`, `pre-push`, and the commit dry run (twice). Wasted: the first test run (the newline) and the search through `target/bins` for an old binary.
4. **Change that would save the most:** before filing an issue from a `Found:`, the driver searches recent commits for the same probe or NK code and, on a hit, files it with "probably fixed by <subject>". The run then shrinks to writing one test.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks the driver to check, before filing, whether a commit pushed after the Found's run already fixed it (this one closed #2655 a day earlier).
   - `wrong I7`: the suspected cause, the checker's tiering of `let NAME: String = "literal"`, was false. The fix was in `text_tiers.nika` `tier_expr`, which never walked a call's option values.
   - `knowledge: Probes | no binary from before a fix remains in target/bins (only the last 3 heads), so the check that a pinning test fails without the fix usually cannot run.`
6. Traps for the next builder:
   - `Fact: Core | nikaia fmt reindents a tests/compiler/tests/*.nika to tabs; run it before pre-push, whose fmt check reads the staged file.`
   - `Fact: Probes | process::run("cat", ...; stdin: process::Input::Text(t)) gives back t without a trailing newline, so a test should print it with println.`
7. `Fact: none`

**Not checked:** after my commit, the editor reported that `std_option_kept_literal_text.nika` changed on disk. I haven't looked at it. It may be another agent's edit, or a late notice of my own `fmt` run; the next session should compare it with commit 4876d4b2.
