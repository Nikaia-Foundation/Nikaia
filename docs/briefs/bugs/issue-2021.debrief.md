(1) The fails-before step cost the most. No saved binary in `target/bins` predates the fixing commit, and building an older one from scratch is not allowed. I spent a turn checking ancestry, then made sure the harness compares stderr instead.

(2) I looked up nothing outside the brief. The facts in the prompt were enough. I found the fixing commit by grepping the git log for "parenthes".

(3) Checks I ran:
- the probe on `$NIKAIA_OLD`, with and without the cache;
- `nikaia lower` to read the tail of the generated Rust;
- a git log grep for the fixing commit;
- the new test in both settings;
- a deliberately filled `.stderr`, to show the harness compares stderr;
- `pre-push` and the commit dry run.

None was wasted. The uncached rerun added little.

(4) Change to the brief for a "probe may already pass" issue: say what to do when no binary from before the fixing commit exists. The brief could allow skipping fails-before and asking instead for proof that the test would catch the defect (for a warning, that stderr is compared).

(5) What the issue lacked:
- `rules-gap`: I13 asks for a test that "failed on the unfixed tree", but when the fix already landed under another issue, no stored binary can show that. No rule says what stands in for it.
- `knowledge: Probes | a rustc warning reaches the user through the program's stderr, so a test pins its absence with an empty .stderr beside the .stdout`.

(6) Facts for the next builder:
- `Fact: Core | target/bins keeps only binaries of recent HEADs, so a fails-before run for a fix that landed earlier has no binary; check with git merge-base --is-ancestor FIX target/bins/<sha> before planning it.`
- `Fact: Probes | nikaia test compares a program's whole stderr, rustc warnings included, so an empty NAME.stderr pins "no warning reaches the user".`

(7) `Fact: none`: no topic section was named, and I measured nothing.
