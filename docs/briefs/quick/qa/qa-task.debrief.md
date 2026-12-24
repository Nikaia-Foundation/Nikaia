**(1) Most turns or time**
Little was wasted. The main work was deciding whether the new NK1106 on the `mut_parameter_parts` fixture was a false refusal: four shapes, then `nikaia lower` showing `fn rebuilt(x: &E) -> &E`.

**(2) Looked up**
The QA brief names no ADRs. I read the test file, the range-spelling rule in `range_spelling.rs`, and the commit a6338b87e6.

**(3) Checks**
I ran the two `it` modules, the four test programs with `--both-settings`, `cargo fmt`, clippy and pre-push. I didn't try the `$NIKAIA_OLD` binaries usefully: the newest was HEAD's own, so that probe told me nothing about before the commit. I did not run the fixed fixture's lowering through rustc.

**(4) One change**
`builder.md` should have a builder that adds or tightens a refusal run `cargo test --test it` for the NK code's neighbours, and `range_spelling` when it adds `.nika` tests. Both red steps would have been caught before commit.

**(5) Issue lacked**
`complete`

**(6) Traps**
Fact: Core | A new `tests/compiler/tests/*.nika` spells ranges `0..<n` (or ends the `for` line with `// the end included`), else `it`'s `range_spelling` is red; run `-- range_spelling` after adding one.
Fact: Core | Check-only Rust tests (`crates/nikaia/tests/it/`) can hold fixtures rustc would refuse, so a new refusal there may be right: `nikaia lower` a fixture's callee to see whether it returns a view before calling it a false refusal.
Fact: Core | `nikaia test --filter` matches program names, so to run several programs make one call per name.

**(7) Work area**
Fact: none
