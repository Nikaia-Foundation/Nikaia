Result: done
Files: examples/foreign-runtime/crossing/contracts/hyper_shim.derived examples/foreign-runtime/overlaps/contracts/hyper_shim.derived examples/foreign-runtime/serve/contracts/hyper_shim.derived examples/foreign-runtime/smuggled/contracts/hyper_shim.derived
Commit: foreign-runtime: the reviewed records hold the shim's hash after the threads-v3 rename
Body: 5754172d3 reworded doc comments in shim/src/lib.rs (threads-v2 -> v3), so the four hyper_shim.derived hashes were stale and NK2505 joined NK2502 in corpus_crossings_and_counters_are_the_toolchains. Prose only; hashes updated.
Pushed: local d8e1558835bdcf7370c0722e6dfa0f0e99ef05c0
Tests: corpus_crossings_and_counters_are_the_toolchains ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: qa-input.txt was in docs/briefs/yaml/, not priority/
Disk freed: none
Reviewed: d68d816b18d27b81164f472860a15ebedb40938cbd080e6b696990a81c7f85e0
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
