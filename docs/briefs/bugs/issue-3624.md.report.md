Result: done
Files: crates/nikaia-compiler/src/trust.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/trust.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/grammar_ascii.rs tests/compiler/tests/a_map_of_made_keys_is_trusted_beside_cli_args.nika tests/compiler/tests/a_map_of_made_keys_is_trusted_beside_cli_args.stdout
Commit: A closure, a range or an inserted value no longer makes a map keyed beside cli::args (ADR-010 D9, ADR-316 D1)
Body: The hasher is chosen per map class (ADR-010 D9: keyed where any key reaching it is untrusted), so the choice follows each map's keys. trust.nika's walk gave up on every closure and range (`else => unread`), and every map of that function went keyed: `tm_walk_expr` now reads a closure as a block (params opaque, its return a keyed class of its own) and a range as its ends, `tm_deps_of` reads a range as its ends, and a two-argument `insert` counts only its key, not the value. Log escaping (ADR-398) now sees literal-made text in a closure as made: grammar_ascii.rs no longer escapes `input`. nikaia fmt also re-indented 4 continuation lines already in trust.nika (takes_the_command_line, tm_env, tm_call_deps, es_sink_name).
Fixes: #3624
Tests: new a_map_of_made_keys_is_trusted_beside_cli_args --both-settings ok; failed on the unfixed compiler (target/bins/819a68246eb7: counts and sized lowered to HashMap); 10 trust/escape program tests ok; nikaia-compiler --lib trust:: ok (0 tests); pre-push green incl. expectations (947); clippy -p nikaia-compiler clean; lower-std fixpoint
Gate: green
Deviation: none
Found: A map keyed by the result of the program's own function stays keyed beside cli::args, so benches/map knuc and churn stay keyed. `use std::cli` / `use std::collections` / `fn plain(state: u64) -> u64 { state + 3 }` / `fn main() throws { let which = cli::args().nth(1) ?? "x"; let mut m: collections::HashMap[i64, i64] = collections::HashMap(); let mut state: u64 = 7; let r = plain(state); m.insert(r as i64, 1); println(f"{which} {m.len()} {state}") }` lowers `m` to `collections::HashMap<i64, i64>`; following a private function whose result is made only of its arguments would give TrustedMap. Traced: trust.nika tm_call_deps `if env.own.contains(name) { return tm_never() }`, on purpose by the header's "Everything not seen is untrusted" (D1 barrier); no decision yet
Found: A `catch` anywhere in a function makes its every map keyed beside cli::args: `use std::cli` / `use std::collections` / `fn main() throws { let which = cli::args().nth(1) ?? "x"; let mut m: collections::HashMap[i64, i64] = collections::HashMap(); println(f"{which}") catch {}; m.insert(1, 2); println(f"{m.len()}") }` lowers `m` to `collections::HashMap<i64, i64>`, should be TrustedMap (key 1 is a literal, ADR-010 D9); the same inside a closure (`xs.iter().for_each fn (k) { println(f"{k}") catch {} }`) fails too. Traced: trust.nika tm_walk_expr `else => { walk.unread = true ... }` has no `catch` arm
Needs: none
Changelog: A map whose keys the program makes keeps the fast hash beside `cli::args` even when its function holds a closure or a range or inserts untrusted values (#3624)
Issue: met I1-I13; its probe as written lacked `use std::cli` / `use std::collections` and passed on develop; the failing shapes were a closure or a `for` over a range in the same function
Friction: none
Disk freed: none needed; target/nikaia-project-tests 560M, / 44G free, no new cache entry over 100 MB
Reviewed: 348cc84bc4a1b541683a89a98d51b01c8c05dfded1a94bdc2df77658d80df410
Pushed: local 6b11e610e9de8798fe335473c82426a35b11660b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
