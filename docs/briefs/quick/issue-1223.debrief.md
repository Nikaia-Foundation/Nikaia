1. **Cost:** The background cycles took the most time: `lower-std`, rebuild and `lower-std`, then clippy (1m 50s) and pre-push with 1011 expectation tests. The killed first run left nothing, so its probe was redone. My probe also needed four tries because of my own syntax slips (`ref` before a parameter name, `_ =>` as catch-all, `List` for `Vec`).
2. **Looked up:** the signature of `check_refusal` (`check_state.nika:690`), the commit that introduced the workaround (6f97fbcf83), and whether any test covered the `self` help of NK2302 (none did).
3. **Checks:** probe matrix on `$NIKAIA_OLD`, `lower-std` fixpoint, both new tests and the neighbouring one with `--both-settings`, `cargo fmt`, clippy, pre-push. Wasted: one `--bless` run on a refused program, which writes no `.stderr`, and a first `cargo build` before any edit, since `$NIKAIA_OLD` was already HEAD's binary.
4. **One change:** say in `builder.md` how to record the `.stderr` of a refused program, since `--bless` does not.
5. **Issue:** `complete`. Its state note already said the probe passes and gave the new path.
   - `knowledge: Probes | A catch-all match arm is written else, a list type is Vec[T], and a lent parameter is name: ref T.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless writes no .stderr for a refused program: write it from nikaia check output, with the path replaced by tests/NAME.nika, and review it.`
   - `Fact: Probes | The catch-all arm of a match is else =>, _ => is refused; the list type is Vec[T], List[T] is NK1135; a lent parameter is xs: ref Vec[T].`
   - `Fact: Core | nikaia fmt --check still names check_keep_marks.nika because of an old if-head shape near line 531 (#4100): diff a formatted copy to see whether your own lines are clean (2026-12-23, 71c4d23245).`
7. `Fact: none`
