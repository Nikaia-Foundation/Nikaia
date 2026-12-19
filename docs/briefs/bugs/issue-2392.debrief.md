1. **Most time:** the two build cycles (cold `lower-std` plus the build, then a fixpoint rebuild). The second build came from a lowered change in `runtime/lowered/`, which I hadn't expected because my `git status` covered only `compiler/lowered`. The cause hunt itself took about 15 turns.
2. **Looked up:** where text `+` is lowered. That is `emit_core_concatenated` (in `emit_core_leaves.nika`), which reads `lent_concatenated`, which `a_concatenated_name` in `check_takes.nika` fills. I also had to find where `for` items are copied out (`copied_view_bindings` in `check_core_stmt.nika`) and which `Plus` impls exist in `concat.rs`.
3. **Checks run:** the probe matrix on the old binary (8 shapes), the cycle, the fixpoint rebuild, the new test plus 5 related tests in both settings, `pre-push`, and the `commit.nika` dry run. Wasted: my grep filter in `run.sh` hid digit-only output, which cost one extra probe run.
4. **One change:** builder.md's cycle line should run `git status` on all of `crates/nikaia-std/src/*/lowered` (runtime too), not only `compiler/lowered`.
5. **What the issue lacked:**
   - wrong I7: the suspected cause (the element type stays `&str`) is not the defect. The `&str` tiering is intended; `a_concatenated_name` dropped view operands, so a `.iter()` item reached `concat::plus` as `&&str`.
   - knowledge: Lowering and lower-std | A text `+` operand lowers as `AsRef::<str>::as_ref(&*x)` only when `check_takes.nika` `a_concatenated_name` puts it into `facts.lent_concatenated`; otherwise it goes to `concat::plus` raw.
6. **Traps for the next builder:**
   - Fact: Lowering and lower-std | A checker change to how `+` lowers can rewrite `crates/nikaia-std/src/runtime/lowered/*.rs` too, so check that directory's `git status` after the second `lower-std` and build once more if it changed.
   - Fact: Probes | `concat::plus` has `Plus` impls for `&str`, `&String`, `String` and `Text` on each side but none for `&&str`, so an NK1343 naming `Plus<&&str>` means an item lent by `.iter()` from a list of text views reached `+` unwrapped.
7. Fact: none
