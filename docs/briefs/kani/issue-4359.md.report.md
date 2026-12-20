Result: partial
Files: tools/kani.nika tests/compiler/tests/kani_driver_names_a_refusal.stdout
Commit: Kani run: each `nikaia test --kani` runs under an 8 GB address-space cap, and the run prints it
Body: tools/kani.nika runs `nikaia test --kani` through `sh -c 'ulimit -v 7812500 && exec ...'`, so its `cargo kani` and CBMC inherit the cap, and prints `memory cap: 7812500 KiB of address space (ulimit -v)` after the loop bound. Measured, the map probe of #4359 (`stored`, TrustedMap insert+get) at unwind 17, every Kani run under `ulimit -v 8000000`, 2026-12-20 on 951a4694e: the plain `kani::proof` with the requires as `kani::assume` proved, 60 s, 941 MB peak RSS in cbmc; the plain proof without the requires 68 s, 977 MB, fails only the `unchecked_add` overflow (expected without the requires); `proof_for_contract` with the issue's requires: CBMC status 6 (out of memory) at 7764 MB after 160 s; the same with `kani::requires(true)` (no requires): status 6 at 7766 MB after 170 s; with the requires plus an explicit `kani::modifies(&raw mut SINK)`: status 6 at 7786 MB after 1224 s; `requires(true)` at Kani's default field sensitivity (no `--max-field-sensitivity-array-size`): no verdict after 17 min, 6.6 GB, stopped; `requires(true)` with task-block's kani_thread_start also resetting the mutable statics SHARED, LATE and SEGMENTS (which Kani's `--nondet-static` makes arbitrary; immutable statics such as CLASS_OF stay as written, checked by a separate probe): status 6 at 7797 MB. goto-instrument `--dfcc --enforce-contract` alone takes 120 s on this harness, a pass the plain harness does not run (its other goto-instrument passes take about 2 s each). So only CBMC's contract instrumentation costs it.
Part: #4359
Pushed: local dba20ea76f549ef969cad1924db90e767c2e929e
Tests: kani_driver_names_a_refusal passes (--both-settings, the stand-in cargo runs through the new sh/ulimit wrapper); `nikaia run tools/kani.nika -- a_map_lookup_is_verified_by_kani` under the cap ends after 5m59s with `refused: __nikaia_kani_stored: no failed check named` and kills nothing; it fails on the old kani.nika too, which has no cap line; pre-push green apart from a warning it already printed
Gate: green
Deviation: item 4 not built: `a_map_lookup_is_verified_by_kani` is left out because it fails the Kani run until the harness is decided; item 3, first branch (the emitter writes a `modifies`) not possible: `stored` has no pointer parameter and a `modifies` cannot name an allocation the function makes; Result is partial, not the issue's `blocked`, because the cap is committed
Found: none
Changelog: Kani run: each `nikaia test --kani`, with its `cargo kani` and CBMC, runs under an 8 GB address-space cap (`ulimit -v`), and the run's last line names it, so a check that grows fails alone instead of the kernel killing other processes.
Issue: wrong I7: the suspected `--dfcc` write-set cost is confirmed for the contract harness as a whole, but neither the requires, the field limit nor the allocator's arbitrary statics is the cause, and an explicit `modifies` does not help
Owner: none
Comment: #4339 the map probe's contract harness runs CBMC out of memory under an 8 GB cap in every `proof_for_contract` variant; plain `kani::proof` with the requires assumed proves it in 60 s (measurements in the commit "Kani run: each `nikaia test --kani` runs under an 8 GB address-space cap")
Friction: a single contract-harness Kani run takes 3 to 20 minutes before it ends out of memory, and the tool's 10-minute foreground limit moved two runs into the background
Disk freed: 761 MB scratch (Kani crate copies); target/nikaia-project-tests 1.9G, / 25G free, no new cache entry over 100 MB
Reviewed: 90eaa3c0f28b325e2014a0b3855b81a6b79838dc4eb3c37cb8916ab99487ffe7
Supervisor: 2026-12-20: accepted as partial; the cap is built. Decided in ADR-proof-kani-v1 D6 amendment 1 (4ad4a2298): a contracted function without a frame gets a plain kani::proof that assumes its requires and asserts its ensures, and is left out of stub_verified. Building it and item 4 is the rest of #4359.
Needs:
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
