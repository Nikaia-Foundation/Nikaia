Result: partial
Files: crates/nikaia-compiler/src/grammar_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/grammar_types.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/toml.nika crates/nikaia/src/migrate.rs crates/nikaia/src/modules.rs crates/nikaia/src/parser/mod.rs crates/nikaia/src/sysroot.rs tests/compiler/tests/grammar_typed_entry_of_another_file.nika tests/compiler/tests/grammar_typed_entry_of_another_file.stdout
Commit: A typed grammar entry G::read[T] is called from every file of its package
Body: The rules that take types were copied by the parser file by file, so a call in another file than the grammar's was never seen. They are copied once every file of the package is parsed (`complete_package`): each file says its typed rules, structs, traits and impls, each call in any file becomes the call of its copy, and the file that declares the grammar makes the copies. A struct the calling file declares is built by `members[S]`, a refusal stands at the call in its own file, and a file parsed again with its tests is completed the same way. The key of a file's lowering reads the calls its grammars are copied for.
Part: #3583
Pushed: local d47531b3f8a58e98f58fdeb6195725317d7f5e5d
Tests: grammar_typed_entry_of_another_file (fails on the old binary with NK1230 and NK1117), every grammar_ program test, lower-std fixpoint, clippy, fmt
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `pub` or private grammar's typed entry, `G::read[T](x)`, may be called from any file of its package, with a struct any of them declares (#3583).
Issue: complete
Friction: none
Reviewed: 25362bf105fe5db013eccf5b980e8773b28fab0c549dd74001e2b15d8b52e87a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
