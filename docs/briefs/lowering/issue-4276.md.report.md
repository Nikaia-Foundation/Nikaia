Result: done
Files: crates/nikaia-compiler/src/bounds_matched.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_matched.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/bounds.rs
Commit: The lowering takes the ledger's proof: the proof's question hashes what the walk reads of the ledgers, not how they are layered
Body: Option (b): the question's ledger part is a sum over function keys of what bm_key_reads (bounds_matched.nika, beside the seven readers it mirrors) reads of the key's entries in layer order, so [published_only, own, library] and [published, std] read alike; walk keys and what any unit is proved with are unchanged. (a) would hand the lowering the phase's layers and touch what it proves with. WALK_VERSION 9.1 -> 9.2 (y: walk unchanged; only the major enters cache keys). Rust touched for #557/#125: bounds.rs question_of, question_asked, new ledger_reads, Hashed.reads.
Fixes: #4276
Pushed: local 282285f9af8d6977b32d3a8a877fcd51252d4013
Tests: cold lower-std (copy of HEAD + change, fresh salt, NIKAIA_LOWER_TIMES=1, load ~3-5): wall 211.3 s -> 176.4 s, compiler files 72.1 s -> 45.0 s; probe counter in proven_taken: compiler package 218 taken, 0 question misses, 76 with no held entry; all packages 267 taken, 1 miss, 107 none; lowered files of the cold copy byte-identical to the checkout's lower-std (diff -rq crates packages); fixpoint lower-std clean; clippy clean; pre-push green but expectations: let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it red, let_moved_read_again red on the old binary 3b2c6f05098a too (not this change)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: lower-std: a cold build no longer proves the compiler's files twice. The lowering now takes the ledger phase's proof for every unit that phase proved, which cuts the compiler package's files time from about 72 s to 45 s.
Issue: met I1-I13; item 2: the units with no held entry (76 in the compiler, 107 in total) are those panics_worth_proving skips (no function whose checks the ledger answers Panics::No), and the lowering's walk cannot be skipped for them: it is what removes their checks. The 1 remaining miss is a one-file dependency package (packages/{json,yaml,db}/src/main.nika, 24-entry ledger) whose published ledger reads otherwise than its own (suspected: prove_with_published adds the contracts its asserts publish), so that unit keeps its own walk as the issue allows
Comment: #3399 cold lower-std after the fix for #4276: wall 211 -> 176 s, compiler files 72 -> 45 s (load 3-5); the ledger phase's panics walk (24.0 s std tier, 34.5 s compiler) is now the largest remaining part
Friction: none
Disk freed: scratch copies of the cold runs (about 3 GB); target/nikaia-project-tests 1.6G, / 27G free of 252G, no new cache entry over 100 MB
Reviewed: 8719a2ed1b52afb8117f4bad15cebf04a6366b875a0509376e240a0fdf30c8b5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
