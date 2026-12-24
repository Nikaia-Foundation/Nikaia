Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs tests/compiler/tests/conversion_after_a_safe_call.nika tests/compiler/tests/conversion_after_a_safe_call.stdout
Commit: emit: a conversion after `?.` takes the number the reach found, not a reference to it
Body: `n?.checked_i32()`, `truncating_`, `bits_as_`, `nanos` and a span's own functions after a `?.` were NK1343 (`TryFrom<&i64>` not satisfied), since the reach's `match` binds a reference; the value is read out with `Borrow`, as `Wide`'s methods already do.
Part: #749
Tests: conversion_after_a_safe_call fails on the old binary (NK1343), passes on the new one under both settings
Gate: green
Changelog: A conversion after `?.` compiles
Reviewed: db3c06508445b3297ad16d333546f5232694b332442e171db8389a852d5bff96
Pushed: local 977da342ef0044fef3d9b3d65d046e3e44909c1f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
