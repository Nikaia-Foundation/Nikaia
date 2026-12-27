Result: done
Files: crates/nikaia-std/src/channel.rs crates/nikaia-std/src/fs.rs crates/nikaia-std/src/net.rs crates/nikaia-std/src/task.rs crates/nikaia-std/src/compiler/check_compare.nika crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/emit_types.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_compare.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/emit_types.rs tests/compiler/tests/a_struct_holding_a_connection_builds.nika tests/compiler/tests/a_struct_holding_a_connection_builds.stdout tests/compiler/tests/a_struct_holding_a_handle_has_no_clone.nika tests/compiler/tests/a_struct_holding_a_handle_has_no_clone.stderr
Commit: A struct holding a socket, file, task handle or channel end builds without a Clone derive
Body: emit_types derives() always wrote derive(Debug, Clone); a struct holding a handle that does not copy (net::Connection, net::Listener, fs::File, process::Child, TaskHandle, Locked, channel::Sender/Receiver) failed in rustc (NK1343). compare_declared now records the declared types CheckComparable::clones refuses (COMPARE_UNCOPIED extended by the six handles) as facts.uncloned, and the emitter leaves Clone off for them; .clone() on such a struct is NK1171 like on the handle itself (Part I 4.7). New Rust for #557/#125: Debug impls for net::Connection, net::Listener, fs::Opened, TaskHandle, channel::Sender, channel::Receiver (precedent: the manual Debug of Tls), one write! each, no decision.
Fixes: #2238
Tests: new a_struct_holding_a_connection_builds and a_struct_holding_a_handle_has_no_clone, --both-settings green; both FAILED on the unfixed binary 25283a77f (NK1343 rustc failure); a_task_handle_is_not_clone, a_shared_in_an_admission_literal_crosses_as_its_field, reflect_access_value, async_admission_tiny_descriptor_ceiling_waits green both settings; lower-std fixpoint clean; clippy -D warnings clean; nikaia-std --lib net/fs/task/channel ok
Gate: green
Deviation: a struct holding SharedMut also loses its Clone derive (SharedMut is in COMPARE_UNCOPIED since #1245), so its .clone() is now NK1171 at check time instead of compiling; consistent with Part I 4.7's copy walk
Supervisor: 2026-11-22: accepted the deviation: a struct holding SharedMut has no Clone derive and its .clone() is NK1171, consistent with Part I 4.7 copy walk and COMPARE_UNCOPIED since #1245
Found: a struct field of type `net::Udp` or `fs::Dir` passes the checker but rustc fails (NK1343, "cannot find type"): `use std::net` / `struct Peer { s: net::Udp, sent: i64 }` / `fn main() throws { println("x") }` on HEAD+fix gives error[NK1343] Internal compiler error at `struct Peer {`; should be a checker refusal (unknown type) or build; cause suspected: the checker's std type table names types the runtime does not define (check: grep Udp crates/nikaia-std/src/net.rs)
Needs:
Changelog: Fixed: a struct whose field holds a `net::Connection`, `net::Listener`, `fs::File`, `process::Child`, task handle, lock or channel end now builds; it has no `.clone()` (NK1171), like the handle it holds.
Issue: meets I1-I13; suspected cause (derive list in emit_types derives) confirmed
Owner:
Comment:
Friction: scripts/probe.nika refuses a probe file under the scratchpad, so probes ran the binary directly
Disk freed: 0 (cache 725M, / 9.0G free, no new entry over 100 MB)
Reviewed: d6fbea5012dbf9a8109602e01e600c7b29a5543c1d15def629891f31d32a5fef
Pushed: local 2de8a3eb4f59deae633e9c18d985deb42768cbee
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
