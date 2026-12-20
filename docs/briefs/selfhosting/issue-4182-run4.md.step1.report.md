Result: partial
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_dependency_record_of_views_handed_back_points_into_self.nika tests/compiler/tests/a_dependency_record_of_views_handed_back_points_into_self.stdout
Commit: A literal of a dependency's record of views handed back points into what it reads
Body: package_borrowing_types (views.nika) counted only the package's own types that hold a view, so `fn view(ref self) -> lib::V { return lib::V { p: self.p } }` inferred no source for its result, the ledger wrote none, and the emitter widened the result to 'static (rustc: lifetime may not live long enough, NK1343). The library ledger's types with `tethered` fields count now too. Found on the way to Parsed::view (#4182 item 4).
Changelog: A function that hands back a literal of a dependency's record of views is tied to what the literal reads, not widened to 'static (NK1343 before).
Part: #4182
Reviewed: e7395c1447a5b709efeb8f60357653f2220a54837fadd0d0de7e57f8de332b3e
Pushed: local fde21304b5b6221eb9f741dca8e08fd8a8d4e73b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
