1. **Cost:** waiting on builds: two `lower-std`/build cycles, each with a fixpoint run and pre-push. Next came about 25 small probes to separate the four causes behind one NK1343.
2. **Looked up:** ADR-collections-v4 D23/D25 (a read of `T?` is one `T?`), ADR-279 D13 (`??`/`?.` on a non-optional warns), and where call arguments are opened (`emit_core_args.nika`) and `let` reads are typed (`check_core_stmt.nika`).
3. **Checks:** old-binary runs, fixpoint twice, filtered tests, clippy and pre-push twice. Wasted: `cargo test -p nikaia-compiler --lib` (0 tests) and one direct `nikaia run` of a test file (refused). My grep dropped the output of the one intermittent failure, so its cause is lost.
4. **One change:** have builder.md say to split an NK1343 probe into one program per expression before planning; `one == null` alone would have shown the undecided part at once.
5. **Issue lacked:**
   - `wrong I7`: it blames an uninferred `Option<&Option<String>>`; the read is flattened, and the open type came from the literal range's `i` in `count::of(i)`.
   - `wrong I5`: the probe cannot print three lines, only the one for `i` = 0.
   - `broke I6`: it needs a decision on `x == null` for a non-`T?`, but was filed as ready to build.
6. **Traps:**
   - Fact: Lowering | In `for i in 0..<3` the lowered `i` is an integer rustc has not settled, so a generic call on it (`count::of(i)`) has an open result type unless the emitter names it.
   - Fact: Core | Write long test runs to a file and grep the file, since an intermittent failure's output cannot be recovered from a filtered pipe.
   - Fact: Core | `lower-std` also rewrites `crates/nikaia/src/lowered.rs` and `crates/nikaia/src/lowered/`, so list those under `Files:` when they change.
7. **Same area next:**
   - Fact: Optional reads | `held_reads` in `check_facts.nika` maps a binding to the read it holds; `emit_arg_a_held_read` in `emit_core_args.nika` uses it to open an argument (2e79c1bd, 2026-12-24).
   - Fact: Optional reads | `let one = m[k] ?? return` handed to a `String?` still loses its `Some(`, while `m.get(k) ?? return` on a map of `String?` works (probed 2026-12-24, before 2e79c1bd's final build; still failing on it).
