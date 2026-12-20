Result: partial
Files: scripts/prover_fuzz.nika tests/compiler/tests/prover_fuzz_names.nika tests/compiler/tests/prover_fuzz_names.stdout
Commit: prover_fuzz.nika: generated loop programs run at off and at on to find wrong proofs
Body: Writes N programs from a seed in 21 loop shapes into target/prover-fuzz/seed-S, runs them with `nikaia test` at remove-bounds-checks:off,remove-overflow-checks:off (--bless) and at on, and names each program that stops at a proof, is refused by a claim shown false, or prints otherwise at on; copies it to target/prover-fuzz/found/.
Part: #2730
Reviewed: ee215bfa990389d5c45bd06bca4557551ef3a5085c331fd373c06c1bc7ad8e9d
Pushed: local acfca3415829f5370764e1e12c56b8e84311c27c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
