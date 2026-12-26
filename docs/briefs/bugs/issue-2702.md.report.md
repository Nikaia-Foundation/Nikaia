Result: done
Files: crates/nikaia-std/src/compiler/types.nika crates/nikaia-std/src/compiler/lowered/types.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_type_its_std_module_does_not_declare_is_refused.nika tests/compiler/tests/a_type_its_std_module_does_not_declare_is_refused.stderr
Commit: Refuse a type written with a std module in front that the module does not declare (NK1135)
Body: Before the fix, `written_at_the_boundary` (types.nika) skipped every name with `::` in it, so `net::Udp`, `fs::Dir` and even `net::Bogus` reached rustc and came back as NK1343 "cannot find type". Now `known_names` also records each module a std ledger key stands in (as `module::`) and the types std declares only through their functions (`html::Raw::new` gives `html::Raw`). `nothing_in_its_module` refuses with NK1135, naming the module's types, a qualified name whose module std knows when nothing declares the name. Left out: modules no std ledger knows (the package's own or a dependency's), and `meta`, whose `meta::Field`/`meta::Type` the compiler answers itself (ADR-grammar-typed-read-v2 D4). `task::Deadline`, a runtime type only the emitter writes (not in std.contracts, spec or guide), is now refused too, which is consistent with ADR-096. Probe `use std::net` / `struct Peer { s: net::Udp, sent: i64 }` / `fn main() throws { println("x") }` gave NK1343 and now gives NK1135 "There's no type called `net::Udp`" (ADR-096, Part III C.1: a type nothing declares is refused, not lowered).
Fixes: #2702
Tests: new a_type_its_std_module_does_not_declare_is_refused passes --both-settings and failed on $NIKAIA_OLD (4x NK1343); reflected_field (4), comptime_calls_a_function_over_a_field, comptime_option_crosses and 6 programs that write html::Raw/task::Adaptive/fs::Seek/thread::Id/io::IoError are green; every qualified std type written in tests/packages/guide/website checks on the new binary (only comment mentions of text::Text and io::Read would now refuse); lower-std fixpoint holds (second run changed nothing, lowered.rs the same); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A type written with a std module in front that the module does not declare (`net::Udp`, `fs::Dir`) is refused as NK1135, with a list of the module's types, instead of failing in rustc as NK1343.
Issue: wrong I7: the suspected cause (the checker's std type table names types the runtime lacks) is false: neither Udp nor Dir is in std.contracts, and `net::Bogus` failed the same way, because types.nika `written_at_the_boundary` skipped every name containing `::`
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 556M, disk 7.1G free, no new entry over 100 MB)
Reviewed: ee964edd1e622b4635a8d7535c5848ff6dae4015a63eae5d2735eabb93622fa4
Pushed: local 562b5e654a46b7abf808ab275c8797cc82e70e0f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
