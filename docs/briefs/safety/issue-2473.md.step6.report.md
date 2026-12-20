Result: done
Files: scripts/java_binding.nika scripts/pre-push.nika .github/workflows/suite.yml
Commit: java_binding, pre-push: the nikaia binary by a literal path, --exe gone (ADR-raw-sinks-1 D10, D11)
Fixes: #2473
Changelog: scripts/java_binding.nika drops --exe and runs target/release/nikaia, else target/fast/nikaia, with bind --project; pre-push.nika runs the page examples with the build's literal path and test --project; CI's Java binding step no longer passes --exe
Reviewed: 49fdbad8b3bb86c9f1f135465c91b19bafad431764bff321bcfbf9aec89e6240
Pushed: local 87ae3d6e8ab061ba3c7d32fdd20c2979e0a4b517
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
