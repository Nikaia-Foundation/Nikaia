Result: done
Files: crates/nikaia-std/Cargo.toml crates/nikaia-std/src/error.rs crates/nikaia-std/src/lib.rs crates/nikaia-std/src/rt/mod.rs crates/nikaia/src/project.rs tests/compiler/tests/a_comptime_runs_without_the_network_parts_of_std.nika tests/compiler/tests/a_comptime_runs_without_the_network_parts_of_std.stderr tests/compiler/tests/a_comptime_runs_without_the_network_parts_of_std.stdout
Commit: std's sockets, TLS and io_uring sit behind a default-on async-io feature
Body: polled, rustls, rustls-native-certs and file-ring are optional deps of the default feature async-io; net, tls, the readiness poller, the io_uring ring and ReadFailed's socket downcasts are gated on it; without it the runtime takes its blocking path. A program that declines the re-entrancy check asks for async-io by name, so its std stays whole.
Part: #2152
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 375b2affb2f4eb4ebc047b9d2c6e3ff36e199f0853de19e70009c62e11a3ff92
Pushed: local 2cdfc536029d05e887934bc067df716343c27ca9
