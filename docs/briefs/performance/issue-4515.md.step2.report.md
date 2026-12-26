Result: partial
Files: crates/nikaia-std/Cargo.toml crates/nikaia-std/src/io.rs
Commit: std asks whether standard output is a terminal with rustix's ioctl on Linux, not libc's isatty: one symbol fewer for the loader, json-small's loader 149,663 to 149,250 instructions
Part: #4515
Changelog: none
Reviewed: 8e4b0a2265177b2134c30dbac1382fba2b036ae54d1661b6e970345722f57b3f
Pushed: local 2e23581dfee5d089894331223ce860fd3127e7ef
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
