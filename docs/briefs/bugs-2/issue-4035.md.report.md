Result: done
Pushed: local a0c6b6e0 (known defect), 7ba59763 (fix, Fixes #4035), d2ca5c94 (pattern fields, Part of #4035)
Commit: a throw through a use ... as alias raises the module's error, and a thrown module struct its own type
Body: Cause traced: throws.nika's error_type read a thrown value's type off its spelling, so `proc::Exit` stayed the alias. The checker's type (CheckFacts::thrown_types) is now asked first, in the throws walk, a lambda's throws and the emitter; the spelling, where still used, is read through the file's aliases. Same cause, fixed with it: `throw db::NotIdentifier { .. }` was recorded as raising `db`, and `d::raw` after `use db as d` under raw-sinks = "warn" recorded no error. Own commit: a pattern over a module's or package's struct bound its fields untyped (NK1343 on `part.bytes.len()`), check_patterns.nika now reads them with fields_of; leaving fields out without `..` there is NK1234 instead of NK1343. Rust changed: one argument in emit/host.rs.
Fixes: #4035
Tests: new a_throw_through_a_module_alias_raises_the_module_s_error, a_throw_of_a_package_s_struct_raises_that_struct, a_pattern_over_a_module_s_struct_types_its_fields: each failed on $NIKAIA_OLD (NK1151, NK1151, NK1343) and passes now. In the second, the last shape of the arm (`{ .. } => 1`) was set after that failing run, which drew the same NK1151. `nikaia test --filter` throw, catch, error, raw_sink, raises, fatal before 7ba59763; pattern, match, catch, struct, variant, arm before d2ca5c94: all green. clippy exit 0, pre-push green on both (expectations 1006 tests). No crate unit tests run.
Gate: green
Deviation: none
Found: throwing a `std` struct that is no error passes the checker and reaches rustc: `use std::io\n\nfn leave() -> i64 throws {\n\tthrow io::BadText { what: "w", bytes: "x".bytes, offset: 7, line: 1 }\n}\n\nfn main() throws {\n\tlet v = leave()\n\tprint(f"{v}")\n}` run with `nikaia run q.nika` on a build of 7ba59763 plus the pattern fix gives NK1343 (`BadText: std::fmt::Display` not satisfied); it should be NK1161 "You can only throw an error", as `struct B { n: i64 }` with `throw B { n: 1 }` draws today (Part I 7.1); traced: a_thrown_type_with_no_error in check_literals.nika returns for every name that contains `::`; suspected that the check also needs the ledger to say which `std` types are errors (settle: look for `Error` in world.library.implementations for `process::Exit`)
Needs: none
Changelog: A `throw` through a module alias (`throw proc::Exit::Code(c)` after `use std::process as proc`) and a thrown struct of a module (`throw db::NotIdentifier { .. }`) raise the type they name, so a `match` over the caught error that names it is complete (was NK1151); a pattern over a struct of a module or a package gives each field it binds the field's type, and one that leaves fields out without `..` is NK1234 (both were NK1343)
Issue: complete
Friction: `nikaia fmt` on check_core_places.nika and emit_core_flow.nika rewrites hundreds of old lines (#4100), so each edit had to be redone on HEAD's text
Disk freed: none; target/nikaia-project-tests 2.9G, 23G free on /, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
