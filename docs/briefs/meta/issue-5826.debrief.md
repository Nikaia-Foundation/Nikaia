Fact: Core | `scripts/probe.nika` always runs `target/fast/nikaia`, whichever compiler starts it, so compare an old compiler by running its binary directly on the file (2026-12-27, 0145ecee)
Fact: Core | `scripts/pre-push.nika` with compiler sources staged can take over 10 minutes on a loaded machine, so run it in the background with a long timeout (2026-12-27, 0145ecee)
