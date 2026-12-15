Result: done
Files: Cargo.lock crates/unsafe/tether/Cargo.lock crates/unsafe/tether/Cargo.toml crates/unsafe/tether/src/lib.rs
Commit: tether no longer builds hashbrown, now that std's map is its own table
Body: Removes `impl Rebase for hashbrown::HashMap` and its test `a_hashbrown_map_of_views_is_rebased_without_a_copy` from tether, and the hashbrown dependency from its Cargo.toml; both lock files regenerated (hashbrown 0.17.1 stays in the root lock for crates outside nikaia-std's graph). No Rust added.
Fixes: #3878
Pushed: local a4c10918786b646022419de07d6b39a5ac370d3a
Tests: `cargo tree -p nikaia-std -i hashbrown@0.17.1` finds no such package; cargo build --profile fast -p nikaia clean; cargo clippy --all-targets -D warnings clean (root and tether workspace); tether's own cargo test 15+2+1 passed; tests/compiler --filter map 151 passed, outputs unchanged
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: tether no longer depends on hashbrown: std's map is its own Swiss table (#3754), so the `Rebase` impl for `hashbrown::HashMap` and the crate went.
Issue: complete
Friction: none
Disk freed: none (cache target/nikaia-project-tests 2.3G, disk 4.1G free; no new entry over 100 MB)
Reviewed: 47d19ba3ad8d0e791e9b65c0696f3cf2d60b760167f71df6cd05882583997495
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
