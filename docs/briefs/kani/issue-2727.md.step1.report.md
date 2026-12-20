Result: partial
Files: tools/kani.nika tests/compiler/tests/kani_driver_names_a_refusal.nika tests/compiler/tests/kani_driver_names_a_refusal.stdout
Commit: tools/kani.nika: Kani over a package's test programs, one line each, exit 1 on a refusal
Body: The driver hands the programs of DIR/tests (default tests/compiler; --shard K/N, --chunk C) to `nikaia test --kani` C at a time and writes `NAME: proved: H harnesses` with the mode's report lines (`unwound:`, `no contract:`, `not harnessed:`, read from the Kani-mode Rust at the program's test place), `NAME: refused: HARNESS: Failed Checks: ...` per harness Kani refused (the failed program run again alone, so Kani's output is its own), `NAME: failed: ...` or `NAME: no crate`; --out FILE for the job's artifact. The test runs it on NIKAIA_KANI_WEAKEN=positives; where cargo-kani is missing a stand-in `cargo kani` reached through CARGO refuses the weakened invariant.
Part: #2727
Changelog: `nikaia run tools/kani.nika` checks every test program of a package with Kani and writes one line per program: proved with its harness count and the Kani mode's report lines, or the harness Kani refused
Reviewed: bc90420b40cf1ab538ba446c8050853f71855585e4b91b5dcbed74a5052ae1fd
Pushed: local fbc33698c2b7f549857a718d92b88be3cb2512ba
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
