1. **Cost:** the build cycle (old `lower-std`, build, new `lower-std`), then undoing `nikaia fmt` on `buffers.nika` and `check_grammar.nika`, where it rewrote unrelated `if` heads.
2. **Looked up:** how an entry's contract is made (`ledger_items.nika`: `input` is `Ty::Unknown`), whether `written_ty` ever gives `Unknown` for a written type (no), the four places asking "is this an entry?", and whether `ParseError` has a `line` field.
3. **Checks:** probes on both binaries, `lower-std` and fixpoint, the new test, six grammar/stream filters with both settings, `it` `grammar_lowering::`/`parse_error::`, fmt, clippy, warnings, pre-push. Wasted: four `error.line` probes, one two-file probe run without a `nikaia.toml`, and a separate `warnings.nika` run that pre-push repeats.
4. **One change:** `builder.md` tells builders to `nikaia fmt` every changed `.nika`; it should say to do so on a scratch copy and carry over only your own hunks when the file still has old-style heads (#4100).
5. **Issue lacked:**
   - `wrong I7`: it said the contract would have to say that a function is an entry; `input: ?` already says it.
   - `broke I7`: the traced cause was not run in its other forms (`catch`, free function, `for` over the result, library function), which failed too.
   - `knowledge: Lowering | A grammar entry's contract has first parameter `input` of type `Ty::Unknown` (written `?`), which no type written in source gives.`
6. **Traps:**
   - Fact: Core | `nikaia fmt` on an older compiler `.nika` (`buffers.nika`, `check_grammar.nika`) rewrites unrelated `if` heads, so format a scratch copy and take only your hunks.
   - Fact: Core | A two-file probe needs a `nikaia.toml` and `nikaia run` inside its folder; `nikaia run src/main.nika` does not see the second file.
   - Fact: Core | `error.line` on a grammar's `ParseError` draws NK1245 because the type has no such field; use `error.message()` or `error.offset()`.
7. **Next builder, grammar entries:**
   - Fact: Grammar entries | `a_grammar_entry` in `ledger_items.nika` answers from a contract whether a function is a grammar's entry; `emit_misc.nika`, `check_grammar.nika` and `buffers.nika` call it (2026-12-24, b38d229d).
   - Fact: Grammar entries | Touched tests: `nikaia test --both-settings --project tests/compiler --filter grammar_stream` (18 tests) and `--filter a_stream_entry` (12), all passing 2026-12-24 at b38d229d.
