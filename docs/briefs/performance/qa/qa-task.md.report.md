Result: partial
Files: benches/perf.baseline
Commit: perf.baseline: brc.nikaia re-recorded 46,687,694 to 32,664,892 instructions after task-block's extend, 30 % under its old line
Body: only the lowering of a stale row (never a raise); check.gate and check.chain are left red, see Needs.
Pushed: local 7550baab49952a83d2015e88913853bc09d5df05
Tests: perfgate --only check.chain reproduces +7.58 %; callgrind with NIKAIA_FRESH_WALKS=1, fast binaries: check.chain 560.7M at 537b40b8, 582.1M at 385382f4 (baseline 541.2M = recorded 1,082,438,762 / 2, since count() sums both the `summary:` and `totals:` lines of a callgrind file); check.gate 1,030.9M and 1,091.5M against baseline 680.8M
Gate: green
Deviation: none
Found: none
Needs: owner decision: check.gate (+60 %) and check.chain (+7.5 %) on x86 are over the baseline before this batch too (537b40b8 already +51 % and +3.6 %), recorded 2026-12-03 (check.gate) and at fad3d8f95 (check.chain); the short check ran them for the first time with 414db422b (the work gate only where the prover's work can change), only arm64's counts were raised (7d647f766); raising x86 is forbidden (perf.baseline header), so the prover's growth since 12-03 needs the owner's decision or a cut
Changelog: none
Issue: complete
Comment: #4549 385382f46 (one worker on a 256 MB thread) costs check.chain +21.3M (+3.8 %) and check.gate +60.7M (+5.9 %) instructions under fresh walks: the lowering's thread-local state and allocator start cold on the new thread; the stack fix could instead run only the deep-method-chain test with a larger stack
Friction: perfgate's count() sums `summary:` and `totals:` of a callgrind file, so every count is twice the instructions (582,230,327 each in check.chain); a figure read from callgrind directly is half the baseline's
Disk freed: none
Reviewed: c3a62bc1533c78c675b7a51370decfa08b4326c6dc75c8c2d0c7842c8f6d7d4e
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
