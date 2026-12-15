Result: done
Files: scripts/slot.nika
Commit: slot picks the directory BASE lies below without taking it from BASE (ADR-raw-sinks-1 D18)
Body: slot_under took BASE as a parameter, so the prover carried BASE's taint into the root of the slots' path and NK1308 warned at `mkdir -p`; main now binds the working directory or the user cache directly, so the root path passes by D18 item 4 and D11.
Part: #2694
Tests: nikaia check scripts/slot.nika clean; slot run with a cwd BASE and a cache BASE, both exit 0; pre-push green
Reviewed: 64fba065f0194eeef9afbaef8d7fa62c817cfea908b51facc032d51417d929b7
Pushed: local 3c79b49b151485fe0b16fc773342ffeec3bccf48
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
