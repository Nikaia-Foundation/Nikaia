Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none run (nothing built); the probe below was run on target/fast/nikaia at a509a92c1
Gate: green
Deviation: none
Found: no decision yet: a Nikaia program (`tools/spec-coverage.nika`, run with `nikaia run`) has no way to get the parser's view of a `.nika` file, which #3659's third kind of evidence ("the construct the section defines, found by the parser, not by text search") needs. Probe: `a.nika` = `fn main() throws {\n\tlet x = 1\n\tmatch x {\n\t\t1 => println("a")\n\t\telse => {}\n\t}\n}`; `nikaia check --json a.nika` prints only `Checked a.nika` (exit 0), `nikaia check --findings a.nika` the same, `nikaia lower` writes Rust, `nikaia lsp` has no semanticTokens or documentSymbol (grep finds neither in crates/nikaia/src), and `crates/nikaia-std/std.contracts` has no entry that parses Nikaia. The parser is Rust (`crates/nikaia/src/parser/mod.rs`, a winnow-grammar `grammar!` block) and builds the AST of `crates/nikaia-std/src/compiler/ast.nika`. Options: (a) an explanation flag such as `nikaia check --constructs FILE` that prints the `Item`/`Stmt`/`Expr`/`MatchPattern` variants and keywords a file uses: a Nikaia walker over ast.nika, plus Rust plumbing through clap `Cli` in main.rs and `project::Explain` in project.rs (more than the clap-only plumbing the facts allow); (b) a `std` entry that hands a program the parsed tree; (c) drop the parser kind and count only citations, `.stderr` codes and EXPECTED.txt. Which one, and its output format, is the open design choice
Needs: supervisor decision
Changelog: none
Issue: broke I6: the issue rests on a form (a program reaching the parser) it did not probe, and none exists; broke I9: the to-build item does not choose how the tool reaches the parser, and that choice changes what gets built (a compiler flag in Rust and Nikaia, or a script only)
Owner: none
Comment: #3659 Blocked before building: no command or `std` entry gives a Nikaia program the parser's view of a file (`nikaia check --json`/`--findings` print only `Checked F`; the LSP has no semantic tokens). The "construct found by the parser" evidence needs a decision first: an explanation flag (e.g. `nikaia check --constructs`, a Nikaia walker over ast.nika plus Rust plumbing through `project::Explain`), a `std` parse entry, or dropping that kind. The other three kinds (citations, `.stderr` codes, EXPECTED.txt) need no new form and can be built once the choice is made.
Friction: none
Disk freed: none (target/nikaia-project-tests 1.3G, / 28G free of 252G; no cache entries made in this run)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Needs: #3666
