Result: done
Files: Cargo.toml Cargo.lock benches/wide-ops/Cargo.toml benches/wide-ops/src/main.rs benches/wide-ops/wide.nika benches/wide-ops/bench.nika benches/wide-ops/README.md
Commit: benches/wide-ops: measure named wide operations (full multiply, carry chain, 128÷64, carry-less multiply)
Body: Seven workloads (bigadd, bigmul 4096-bit; Miller-Rabin mulmod; wymix; PCG64; CRC-64/ECMA-182; GHASH-style GF(2^128)) as today's Nikaia (wide.nika), the same algorithm in Rust (emu) and tuned Rust (native: u128, _addcarry_u64, PCLMULQDQ; mulmod also u128rem and DIV r64); bench.nika builds, compares outputs byte for byte at N and 2N, counts callgrind per unit of work; README holds method and table. Result: nikaia ≈ emu (within 3 %) on six of seven, so the gap is the missing instruction: native is 2.9× (pcg64, crc64) to 7.5× (bigadd) fewer instructions; u128 % is a __umodti3 call (1.6× Montgomery); the DIV row counts 0.5× but callgrind ignores DIV latency; ADCX/ADOX not measured; mulmod's nikaia row is 18 % above emu (language cost, not chased). The Rust added is a bench crate (benches/wide-ops/src/main.rs), the baseline the issue orders.
Part: #876
Tests: bench.nika run in full (15 s): every program prints the same checksum at N and 2N; cargo clippy -p wide-ops-bench --all-targets -D warnings clean; cargo fmt --all; pre-push green (index, fmt, adr-refs, badges, version)
Gate: green
Deviation: the script is bench.nika, not a shell script in the pattern of brc.sh (CLAUDE.md: helper tools are Nikaia); the issue's decision proposal (label decision) is the supervisor's, put as Comment: #876
Found: none
Needs: none
Changelog: none
Issue: broke I13: the issue's decision-proposal step (relabel to `decision`, write the paper) needs GitHub and is the supervisor's (I9), not a builder's To build item
Owner: none
Comment: #876 Measured (benches/wide-ops/README.md, callgrind instr per unit, native = tuned Rust): bigadd Nikaia 7.5× native, bigmul 4.8×, Miller-Rabin mulmod 2.5×, wymix 4.0×, PCG64 2.9×, CRC64 2.9×, GHASH 6.5×; the same algorithm in Rust matches Nikaia within 3 % on six of seven, so a named op reaching the instruction closes the gap. u128 % = __umodti3 (1.6× Montgomery-u128); DIV r64 counts 0.5× but its latency is invisible to callgrind, so wide_rem vs Montgomery needs a cycle check. ADCX/ADOX not measured. Ready for the decision proposal (ops, names, (lo, hi) order, types, wide_rem's hi < m guard).
Friction: none
Disk freed: target/wide-ops-bench 2.0M; target/nikaia-project-tests 2.1G, disk 11G free, no new cache entries over 100 MB
Reviewed: cd58f88b61c8eed9be7188536b2cbb99393748d6cf043d046d1ae21d8c309647
Pushed: local 87b34eaf1373cb1e42e1f68b533a2de6e867100b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-20: auto-accepted (Result/Deviation as written)
