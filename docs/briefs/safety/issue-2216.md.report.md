Result: partial
Body: env::var/env::vars get ledger key provenance_by=name|prefix: a literal name no CGI name (HTTP_*, RFC 3875's 17) can match is trusted, others stay untrusted (trust.nika read_by_operator, read by prover_calls, tm_call_deps, contracts/trust.rs); trusted: option removed; [build] environment=operator|untrusted with --environment (std_ledger clears provenance_by at untrusted); Rust added: clap flag, setter, std_ledger switch, 3 lines trust.rs; website example reads HTTP_X_DEPTH
Part: #2216
Pushed: local 7c71533c3c0f056b461b67e0bf5bf35a0e373fb6
Tests: tests/compiler env filter --both-settings 7 passed (the new an_environment_variable_is_the_operators_unless_a_host_fills_it fails on the unfixed binary: 0 passed 1 failed); it contracts:: manifest:: 64 passed; nikaia --lib contracts:: project:: 13 passed; lower-std fixpoint clean; clippy, fmt green
Gate: green
Deviation: D1, D2 and D4 in one commit: the new test covers both the name rule and the manifest key, so splitting it would leave a red test in the first commit
Found: D3 (a privileged start stops before main) needs getauxval(AT_SECURE) on Linux and issetugid() on macOS/BSD, and Nikaia cannot call a C function: `extern fn getauxval(kind: u64) -> u64` followed by `fn main() { println(getauxval(23)) }` draws `error: Expected `{` here, but found `fn`` (an extern fn without a body is refused); nikaia-std has no libc dependency, so the check would be new Rust (an unsafe crate beside crates/unsafe/child-usage, emitted as a call in emit_entry.nika entry_point before `reads`, skipped where the build's environment is untrusted); no decision yet
Found: `.first()` unwrapped with `??` and then matched lowers a `ref` binding Rust refuses: `enum E { A { text: String, n: i64 }, B }` / `fn first_text(v: ref Vec[E]) -> String? { let first = v.first() ?? return null; return match first { E::A { text, .. } => text.clone(), else => null } }` / `fn main() throws { let v = [E::A { text: "x", n: 1 }, E::B]; println(first_text(v) ?? "none") }` gives NK1343 (rustc: cannot explicitly borrow within an implicitly-borrowing pattern), lowered `E::A { ref text, .. }`; with `v.get(0)` in its place it prints `x` and lowers `E::A { text, .. }`; suspected: the emitter's binding mode for a local bound from `first` (emit_core_places.nika lines 64-71 name get/first/last; the check: trace why `first` is not taken as a reference where `get` is)
Needs: supervisor decision: write ADR-397 D3's start check as Rust (a crates/unsafe crate over libc getauxval/issetugid, called from the emitted main) or wait for Nikaia to call a C function
Changelog: The environment is the operator's: env::var and env::vars are trusted except a name a CGI host fills (HTTP_*, RFC 3875's) or one not known while building; their trusted: option is gone; [build] environment = "untrusted" (or --environment=untrusted) makes every variable data from outside (ADR-397 D1, D2, D4)
Issue: wrong I-probe: the issue's probe calls text::len (NK1171), and its "after: checked, builds" is wrong, since an unproved assert on an operator's value is NK1300, a claim checked as any other
Comment: #2216 Built D1, D2, D4 and the website; D3 (the run-time check before main) waits for a decision, as Nikaia cannot call getauxval/issetugid and std has no libc
Friction: none
Disk freed: none needed; target/nikaia-project-tests 349M, / 22G free; new entry over 100 MB: rlib/df8bcfe6 345M
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-11-19: accepted; D1, D2, D4 built here (7c71533c), D3 built by #2239 (69aff6b7).
