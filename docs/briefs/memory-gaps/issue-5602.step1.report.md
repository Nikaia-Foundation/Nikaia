Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/sharing.rs crates/nikaia-compiler/src/sharing.nika crates/nikaia/src/emit/mod.rs crates/nikaia/src/ledger_columns.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/ledger_columns.rs crates/nikaia/src/modules.rs crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/nikaia.lock tests/compiler/src/shared_count_beside.nika tests/compiler/src/shared_count_beside_caller.nika tests/compiler/tests/shared_field_of_a_type_beside.nika tests/compiler/tests/shared_field_of_a_type_beside.stdout
Commit: One count for a Shared field over a package's files (#5602)
Body: Probe: src/tree.nika "struct Tree { name: String, n: Shared[i64] }" and src/main.nika, whose main hands "Tree { name: "b", n: Shared(2) }" to async(detached), run with "nikaia run src/main.nika". Expected "b 2" (ADR-037 D7: one allocation has one count); actual NK1343, mismatched Shared types or "cannot be sent between threads safely"; a value put into a keep in the other file fails alike. Cause: each file chose its counts alone, so the using file wrote the atomic Shared and the declaring file the plain one. Now sharing_outside (sharing.nika) collects, over the files of one package, the slots a file crosses or keeps but another declares, and every file of the package is lowered with that set. A package whose files hold no Shared slot skips the pass. Where nothing crosses a thread the keeps decide, so every struct's Shared fields are noted there. An impl beside a foreign type no longer counts as declaring it. Rust plumbing only, for #557 / #125: PackageSharing in modules.rs, one field in emit/mod.rs, project.rs and sysroot.rs. Std and the compiler's own lowering use no package table, as before.
Part: #5602
Pushed: local 3bd4b2c4c166a577a9b8e847e097bc1435b0aafc
Tests: shared_field_of_a_type_beside with src/shared_count_beside*.nika (NK1343 on the unfixed compiler)
Gate: green
Changelog: A struct with a private Shared field may be declared in one file of a package and handed to a task or a keep in another; both files use one count.
Reviewed: 4e5e39552ccc6b7c5fbf9b4072874c0ae61f9e10404def56a54cbc700062df0e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDucKZYQzVaLZRap4Fo
