1. **Most time:** three cold `lower-std` passes of about 3 minutes each, to fix Nikaia slips I could have avoided. These were `text[..<at]`, `chars()` and `is_ascii_alphanumeric` (NK1214, NK1353, NK1171), a literal-list loop pushing views (NK1102), and a use of `triple` after it had moved into `build_args`. I also spent many turns tracing how the three generated manifests reach Cargo: `project_drive`, `comptime_bundle` and `grammar_run`.
2. **Looked up that the brief could have handed me:**
   - all three manifest writers and where each runs Cargo;
   - the `cargo-fresh` key, which reads Cargo.toml and Cargo.lock;
   - how a native Rust dependency is declared in `nikaia.toml` (`{ type = "rust", path = ... }`);
   - the existing test `std_is_compiled_optimized_in_every_build`;
   - `nikaia test` has no `--skip` flag.
3. **Checks:** run and useful were callgrind on two probes, `cargo build -v` in a scratch target dir, the new test against both binaries, `std_compiled_once`, `parser_grammar_words`, one build-time test, `--lib project::` in two crates, clippy and pre-push. Wasted: the #3490 println probe as a measure of this change, since it reaches no std dependency. Also my first `--skip` invocation.
4. **Change that would have saved the most:** builder.md should say that compiler `.nika` text code uses `before`/`after`, `.scalars` and `.clone()` on literal views. Paste the five NK codes above with their fixes, so they are caught before the first `lower-std`.
5. **What the issue lacked:**
   - `rules-gap`: the decision comment names `Workspace::render` and `cr_std_profile`, but not the third writer (`gr_manifest` / `grammar_run.nika`), nor the `cargo-fresh` key that the manifest must be final for.
   - `wrong I5`: the done-when probe (100 000 `println` lines) cannot show this change, because that probe reaches no crate of std's tree. A memchr-bound probe is the one that measures it.
6. Traps the next builder will meet:
   - Fact: Lowering and lower-std | In `project_drive_drive_to`, `triple` is moved into `build_args`; a later use makes the tiers lend the list's items (NK1102 at `project_drive_handed`), so call `host.target_triple()` again.
   - Fact: Core | `nikaia test` takes `--filter` and `--bless` but not `--skip`, which belongs to cargo's `it` tests only.
   - Fact: Lowering and lower-std | `for a in ["x", "y"] { v.push(a) }` into a `Vec[String]` is NK1102 (the items are literal views); write `v.push(a.clone())`.
7. Work-area facts:
   - Fact: Build profiles | The generated manifests get their std-tree entries from `cr_std_tree` and `cr_std_tree_profile` in `comptime_driver.nika`, cached in `std-tree` beside each manifest; the tests are `std_s_dependency_tree_is_compiled_optimized` and `std_compiled_once`.
   - Fact: Build profiles | Measure with `valgrind --tool=callgrind BIN | cat >/dev/null` after `nikaia build`; 200 000 lines through `lines()` and `contains` count 420,186,337 Ir at a81e01898 and 233,033,458 at 5c7fb99d (2026-12-19).
   - Fact: Build profiles | The #3490 println probe counts 44.9 M Ir (449 per line) at a81e01898, 2026-12-19, both before and after 5c7fb99d.

`comptime_driver.nika` changed on disk after my commit. That change is not mine, and I left it alone.
