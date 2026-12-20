Result: partial
Files: crates/nikaia-std/src/net.rs crates/nikaia-std/src/net_raw.rs
Commit: std::net names the platform's Instant (crate::time::Instant), so a wasm32-unknown library builds again
Body: net.rs and net_raw.rs named std::time::Instant while runtime/lowered/net.rs passes time::Instant (HostInstant on wasm32-unknown, #4291); rustc refused it with E0308 and wasm_library_exports_its_entry_points failed with NK1343. ready() reads the left time with InstantSince::since, which is zero when late like saturating_duration_since.
Pushed: local 3cb39fa25566682a54651ef2925db84db760b270
Tests: wasm_library_exports_its_entry_points ok; wasm32 std builds; native build ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: 2190835989d02cd7e4f89533b31dd6094f5de6466206cfea3a490ed16001b6b1
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
