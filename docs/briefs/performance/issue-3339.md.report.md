Result: partial
Files: none
Commit: none
Body: winnow-grammar branch claude/spare-across-parses (04f31cb, on main 3a1f20e; claude/spare-across-parses-at-pin 8ea6cc9 is the same change on the pin 8fdaf9c): stream entries start from Spare::kept(), the room the last parse on the thread put back; the first parse on a thread keeps nothing, so no TLS destructor is registered; 4 tests in tests/spare_kept_test.rs pass, fmt and clippy clean, CHANGELOG entry
Pushed: none
Supervisor: 2026-12-08: accepted as partial; the winnow-grammar PR from claude/spare-across-parses waits for the owner's go together with the other winnow-grammar branches, then the pin moves
Tests: winnow-grammar `cargo test --test spare_kept_test` 4 passed; Nikaia unchanged, nothing committed
Gate: green
Deviation: no capacity hint: no caller (Nikaia's runtime entries) has a size to hand over; a kept room that outlives the parse makes one unnecessary
Found: none
Needs: owner review and merge of the winnow-grammar PR from branch claude/spare-across-parses (builders have no GitHub: the supervisor opens it); then the pin moves in Cargo.toml:34 and crates/unsafe/task-block/Cargo.toml:21, which needs the Nikaia changes that winnow-grammar main (3a1f20e) asks for (built against it today, the yaml package gets NK1343 in parse_bytes)
Changelog: none in Nikaia until the pin moves; on the pin move: "A parse's event sink keeps its room for the next parse on the thread: yaml events over the suite 2.5 % fewer instructions"
Issue: met I5 and I7: "grown afresh per document" is per parse, which the bench does once per file; no probe or measure command named
Comment: #3339 Built in winnow-grammar, branch claude/spare-across-parses (at the pin: claude/spare-across-parses-at-pin, 8ea6cc9). Callgrind Ir 2026-12-07, at-pin build vs 8fdaf9c, release + lto, without glibc's per-process /proc/self/maps read (pthread_getattr_np; it differs by about 2.4k between two binaries of different layout): events suite 6,347,860 to 6,186,210 checks off (-2.5 %), 7,411,314 to 7,244,169 on. Single-document cases (small, large, deep, scalars) and every load case are +1.1k to +1.6k in count.sh's runs. Per function on small (checks off), the change itself costs about 30 Ir (drop glue of KeptSpare plus the flag read); the rest is the maps read. load gets no gain: it does not grow a sink across parses. So strictly, "no case slower" is missed by about 30 Ir per process.
Friction: a member build's winnow-grammar line is baked into the compiler (project.rs:5480, env!("NIKAIA_RUNTIME_WINNOW_GRAMMAR")), and cargo runs from the cache's tools dir, so neither NIKAIA_SYSROOT nor a project .cargo/config.toml [patch] tries another rev; it took a CARGO_HOME with a config.toml [patch] (registry and git linked in); callgrind_annotate showed ??? for one binary's names until it was copied to a new path
Disk freed: 6490 MB scratch; target/nikaia-project-tests 2.9G, / 8.4G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
