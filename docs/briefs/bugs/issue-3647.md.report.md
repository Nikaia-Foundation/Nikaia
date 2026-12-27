Result: done
Files: crates/nikaia-std/src/kind.rs crates/nikaia-std/src/map.rs crates/nikaia-std/src/net.rs scripts/area-tests.txt tests/compiler/tests/std_contracts_hand_entries_agree_with_rust.nika tests/compiler/tests/std_contracts_hand_entries_agree_with_rust.stdout
Commit: Check std.contracts' hand entries against their Rust signatures
Body: New test program std_contracts_hand_entries_agree_with_rust reads each hand-written [fn] entry, finds the Rust fn it names in crates/nikaia-std/src (impl owner, module, #[path] module, pub use re-export), and prints each parameter the ledger lends that the Rust takes whole, each it hands over that the Rust takes as &T, and each count or name that differs; area-tests.txt runs it when std.contracts or crates/nikaia-std/src is staged. Today's ledger agrees on lending (270 entries matched); six Rust parameter names differed from the ledger's and are renamed to them (kind::scalar/hand/text/bytes x->value, HashMap::extend iter->pairs, Entry::or_insert default->value, or_insert_with default->f, net::Stream::of connection->conn), no behaviour change.
Fixes: #3647
Tests: new test passes both settings on today's ledger; the same check run on std.contracts from before #3635 (11187fca7^) reports `kind::hand` value and `simd::select` a, b as lent but taken whole; before the renames it reported the six name differences; pre-push green (area-tests std_contracts_hand_); cargo fmt check, clippy -p nikaia-std clean
Gate: green
Deviation: options (after `;`) are not checked for lending (handed as written), nor `?` types, `mut` params or Rust `impl AsRef<..>` params; an option may have no Rust parameter (HashMap(capacity:) is emitted as with_capacity)
Found: none
Needs: none
Changelog: std.contracts' hand-written entries are checked against the Rust they name — a lending, count or name disagreement fails the short checks
Issue: ok; it did not say that entries the emitter writes as other Rust (Wide::*, SharedMut::*) have no Rust fn of that name to check
Friction: none
Disk freed: none (target/nikaia-project-tests 766M, / 43G free; no new entry over 100 MB)
Reviewed: 1fef7c671f6d162e0e5f9237b13030023fe9e9191fd1604af788a4d7ff05975a
Pushed: local 854e2854aa999bffdf1a02196fa13221ef7a8130
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
