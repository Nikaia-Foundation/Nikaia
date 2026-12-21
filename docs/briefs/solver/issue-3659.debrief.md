1. **Most time:** the full runs on the checkout. The first ran serially for 7 minutes, then failed on a test's `.stdout` that is not UTF-8. After that I ran it with eight checks at a time (3.5 minutes), and once more after adding the Rust evidence. The hand-checked sample took about 10 turns of greps.
2. **Looked up:**
   - how `specbook.nika` counts `nika` blocks, to map `EXPECTED.txt` lines to sections;
   - the output of `check --constructs`, including its `--- FILE` header when a file has several units;
   - the `Expr` variants in `ast.nika`;
   - the `tools/self-hosting.nika` pattern;
   - the `par_iter(limit:)` syntax.
3. **Checks:** `nikaia check` on the tool (cheap, useful), the test with `--bless` and `--both-settings`, and `pre-push`. The serial full run was wasted: a 30-second run on a few files would have found the non-UTF-8 crash.
4. **Most savings:** builder.md could say that a tool which spawns one process per test program uses `par_iter(limit: N)` from the start. It should also be tried first on a small sample, never first on the whole tree.
5. **What the issue lacked:**
   - `broke I9`: the third *To build* item asks for a comment on the issue, which needs GitHub.
   - `rules-gap`: the issue counts only test programs as evidence, but many rules are checked only by Rust `it` tests (102 codes). It also had no rule for what one section citation proves.
   - `knowledge: Tests and the gate | crates/nikaia/tests/it/*.rs cite sections and name NK codes as much as the test programs do, so any coverage count must read them too.`
6. Traps for the next builder:
   - `Fact: Tests and the gate | some tests/compiler .stdout files are not UTF-8 (print_bytes_writes_them_unchanged), so a tool reading them with fs::read_to_string needs a catch.`
   - `Fact: Scripts | a tools/*.nika that takes a root directory or a binary path from cli::args or env draws NK1308; run it with dir: set and a fixed relative target/fast/nikaia, which a test can symlink in its scratch dir.`
   - `Fact: Core | several specified NK codes (NK2301, NK1218, NK1304, NK1356) are named by no compiler source, so a grep for "who emits NKnnnn" can come up empty for codes the specification lists.`
7. Spec coverage (new section):
   - `Fact: Spec coverage | nikaia run tools/spec-coverage.nika [-- --summary] in the repository root; test spec_coverage_table; the section-to-construct table is defined_by in the tool.`
   - `Fact: Spec coverage | on 2026-12-12 at 55bcb4e3f: 116 sections, 1045 rules, 3241 programs; 664 checked by a program, 282 only by a Rust test, 97 with no evidence; 3.5 min wall with par_iter(limit: 8), 7 min serial.`
   - `Fact: Spec coverage | in a sample of 24 rows (2026-12-12, 925cf540), code evidence was right every time and section-citation evidence was wrong in 4 of 9, so citations overstate.`
