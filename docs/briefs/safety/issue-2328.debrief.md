1. **Most time:** waiting on two build cycles (the first `lower-std` plus build, then the fixpoint build). After that, finding that the expected result in the Found went against Part I 2.5 and ADR-319 D4.
2. **Looked up:** ADR-319 D4 and Part I 2.5, which say an `f"…"` takes the type its use asks for and refuse a path hole in text with NK1201. Also where that check lives: `check_core_expr_interpolated`, `a_name_in_text` and `path_holes`.
3. **Checks:** the probe on HEAD; the old-binary check of the test; the cycle and the fixpoint; the new test on both settings; 11 related tests; `it` `file_paths::` and `literals::`; clippy; fmt; pre-push. Mostly wasted: the 11 related tests and clippy, since only the checker's diagnostic path changed. My first `--bless` was also wasted: it writes nothing when the `.stderr` file does not exist yet.
4. **One change:** issues filed from a Found should cite the ADR or Part I section that decides the expected output. A one-line "the spec says NK1201 here" would have saved the spec search and the doubt.
5. **What the issue lacked:**
   - `wrong I5`: the expected output ("`arg` is `String`", "prints `hi`") goes against Part I 2.5 and ADR-319 D4. The right expected result is NK1201 at the hole.
   - `wrong I7`: the suspected cause ("takes the type of its first hole") was false. Any path hole makes the `f"…"` `fs::Path`, and NK1201 is only checked where the `f"…"` stands at the use.
   - `knowledge: Probes | the checker types an f"…" with any fs::Path hole as fs::Path (path_holes), and the text uses get NK1201 only through a_name_in_text's callers.`
6. **Traps:**
   - Fact: Probes | `nikaia test --filter NAME --bless` writes no `.stderr` for a new test until an empty `NAME.stderr` exists, so `touch` it first.
   - Fact: Probes | a path in a hole of an `f"…"` used as text is refused with NK1201 by ADR-319 D4, so a probe expecting it to run is wrong; write `{p.to_text()}` or `{p.display()}`.
