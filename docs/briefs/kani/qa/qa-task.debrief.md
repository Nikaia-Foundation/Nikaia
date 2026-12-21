1. **Cost:** Finding why the existing `tools/kani.allow.toml` did not silence NK1308. I read ADR-raw-sinks-1 D11, D15 and D20, then grepped the compiler for a reader of `.allow.toml` and found none. The rest of the run was small.
2. **Lookups the brief could have handed me:**
   - Whether the `.allow.toml` feature is built. It is not, so the commit that added the file admitted nothing.
   - Which `warnings.nika` arguments count files. With no path argument it prints "0 files counted", which looks green.
   - How `run_tests` already avoids a stranger-chosen root: `process::run(...; dir: project)`.
3. **Checks:**
   - Useful: `nikaia check tools/kani.nika` (showed the warning's help text), `warnings.nika` with explicit paths, and `nikaia test --filter kani_driver`.
   - Wasted: the first bare `warnings.nika` run (0 files), and a `sed` replace in the test that did nothing.
4. **Brief change:** For a `warnings red` QA, say that `warnings.nika` needs PATHS to count anything. Also say whether `.allow.toml` files are read yet.
5. **Issue lacked:** `knowledge: Core | tools/NAME.allow.toml (ADR-raw-sinks-1 D20) has no reader in the compiler yet, so it admits nothing and NK1308 stays a warning.` Otherwise `complete`. The warning was exact, and the input log named file, line and code.
6. **Traps:**
   - Fact: Core | `scripts/warnings.nika` with no PATHS reports "0 files counted" and green; pass the changed `.nika` files.
   - Fact: Core | An `fs::Root::Dir(x)` whose `x` comes from `cli::args` draws NK1308, and the `.allow.toml` of ADR-raw-sinks-1 D20 does not silence it today. Run the command with `process::run(..; dir: x)` instead, or use a literal root.
   - Fact: Core | NK1350 "only lent" marks a `.clone()` on a `String` passed to a parameter the callee only lends, so pass the value itself.
7. **Topic section:** Fact: none
