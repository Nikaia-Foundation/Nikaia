Result: done
Files: crates/nikaia/src/comptime_run.rs tests/compiler/tests/comptime_value_kept_per_architecture.nika tests/compiler/tests/comptime_value_kept_per_architecture.stdout
Commit: comptime: a kept value is keyed by the target's architecture as well as its CPU level, so a cross build no longer answers target::has for this machine (ADR-371 D6)
Body: `ComputeHost::value_key` (crates/nikaia/src/comptime_run.rs) keyed a kept `comptime` value by the CPU level but not by the architecture. Each architecture's baseline is the empty level, so a `check`/`build --target aarch64-linux` stored aarch64's `target::has(ByteLookup)` = true under the key that a later plain x86-64 build read: fannkuch-redux `speed.nika` then took its vector path with byte-by-byte lookups at x86-64. The key now ends with the architecture (`cpu_arch()`, shared with `BundleHost::cpu_arch`, which already keyed the bundle run by it). Rust: an existing host method of the Rust comptime adapter, a one-line key change, for #557 / #125. Test comptime_value_kept_per_architecture failed on the unfixed compiler (`x86_64: byte lookup true, expected byte lookup false`) and passes now. Found on the way to #4417.
Changelog: A `comptime` value that asks `target::has` is kept per target architecture: a build for this machine no longer reads the answer that a build for another architecture left in the cache (ADR-371 D6).
Reviewed: 6a451b9234a7433396a941eca9cdbaf57c256bd090f0893b0f4ae36b8369744d
Pushed: local 4c03bedf2e4fa72a138e69528a704e05c535e0cd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
