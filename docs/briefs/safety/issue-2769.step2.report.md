Result: done
Files: benches/brc/brc.sh benches/brc/fast-unsafe.nika benches/brc/fast.nika benches/brc/naive.nika benches/brc/scan.nika benches/game/game.nika benches/game/k-nucleotide/main.nika benches/game/k-nucleotide/speed.nika benches/wide-ops/bench.nika benches/wide-ops/wide.nika examples/1brc.nika examples/access-log/nikaia.toml examples/access-log/src/main.nika examples/config/nikaia.toml examples/config/src/main.nika examples/json/nikaia.toml examples/json/src/main.nika examples/k-nucleotide/nikaia.toml examples/k-nucleotide/src/main.nika examples/report/nikaia.toml examples/report/src/main.nika examples/tally/nikaia.toml examples/tally/src/main.nika 
Commit: Programs trust through their manifest: benches and examples move trusted: true to [trust] (ADR-trust-v1)
Body: each example package's nikaia.toml gains the [trust] keys its reads need and its trusted: markers go; 1brc.nika is one file and names its [trust] in the header; the benches' generated manifests (brc.sh, game.nika, wide-ops/bench.nika) write [trust] for the programs they build, and the bench sources lose their markers.
Part: #2769
Reviewed: 0df95ea6a58083092c5c2a20f3b48542ce0168998fc7d269d542b9db7ed55eb2
Pushed: local e61f091be30fe5f79c17713d3ad07f1219bf361e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
