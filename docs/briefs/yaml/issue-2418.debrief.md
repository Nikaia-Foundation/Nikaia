1. **Most time:** waiting on the long background runs. The full `bench.nika` (about 30+ minutes) and the package tests ran twice, because I first kept only the last 25 lines of output and lost the failing test's name. Building the events program also took 2.5 minutes per setting.
2. **Looked up:** which grammar form reaches `rt::find`. That meant reading winnow-grammar's macros in `~/.cargo/git/checkouts/.../codegen/expr.rs` (`char_loop_scan`, `generate_skip_to`, at most 3 one-byte stops, upper-case rule = lexical). I also had to find where the generated `grammar!` text lands (`target/nikaia/gen/yaml/yaml.rs`) and how `bench.nika` builds and runs `events.off`.
3. **Checks run:** callgrind before and after on scalars, deep and large; `cmp` of the outputs; the package tests twice; the full bench once; `pre-push`. Wasted: the first package-test run (output cut to 25 lines, and `facade` failed because `scripts/` was missing from the scratch copy) and one probe build that refused a list argument to `trim_end_matches`.
4. **One change:** a facts line naming the vectorised grammar forms and where their generated text lands. It would have replaced about 10 turns of reading winnow-grammar.
5. **What the issue lacked:**
   - `wrong I7`: it calls comments per-byte, but `Comment` already lowers to memchr's `scan_to_line_ending`.
   - `broke I5`: the plain-scalar stops `:`, `#`, line break are not where a scalar ends (trailing blanks), and the issue gives no property to check that against.
   - `knowledge: Measuring | events.off is built by copying events.nika into a project with bench.nika's toml and callgrinding it with the input path as its argument`.
   - `knowledge: Probes | a grammar form vectorises only as until(...) or (not(a) not(b) not(c) any)+ in an upper-case rule, at most 3 one-byte stops (winnow-grammar codegen/expr.rs char_loop_scan)`.
6. **Traps for the next builder:**
   - `Fact: packages/ | a package's tests renumber tests/bounds.stdout when lines are added above the reported sites; re-record it from the run's output`
   - `Fact: packages/ | building or testing a package rewrites its tracked nikaia.proofs/contracts/lock; run it in a git-archive scratch copy (with scripts/) when another agent has edits there`
   - `Fact: Core | never pipe a package test run through tail; write it to a file, since the failing test's name is printed near the top`
