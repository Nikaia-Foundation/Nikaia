Result: done
Files: examples/access-log/nikaia.contracts examples/access-log/nikaia.derived examples/config/nikaia.contracts examples/config/nikaia.derived examples/json/nikaia.contracts examples/json/nikaia.derived examples/k-nucleotide/nikaia.contracts examples/k-nucleotide/nikaia.derived examples/report/nikaia.contracts examples/report/nikaia.derived examples/tally/nikaia.contracts examples/tally/nikaia.derived 
Commit: Example ledgers name the [trust] key that trusts each read (ADR-trust-v1 D5)
Body: nikaia build re-run in each example package after its [trust] move: nikaia.contracts' trusted rows now name the [trust] line and the key per call, nikaia.derived records the new source hashes. The nikaia.lock rewrites the build made (registry versions) are left out.
Part: #2769
Reviewed: 6b6215506079fe3964961ab4e18bcec2646c7d5db3acec7295320cb2f99c88b6
Pushed: local 7f2895bc16e4d7baafe59bd445fdbda1a7dda497
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
