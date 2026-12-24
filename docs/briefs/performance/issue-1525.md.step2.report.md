Result: partial
Files: crates/nikaia-std/src/error.rs tests/compiler/tests/a_failing_call_that_succeeds_touches_no_stack.nika tests/compiler/tests/a_failing_call_that_succeeds_touches_no_stack.stdout
Commit: The throw path is cold: throwing and the envelope constructors are never inlined (ADR-failure-return-1 D1)
Body: `throwing`, `raise`, `Site::refill` and `From<E> for Thrown<E>` are `#[cold]` and `#[inline(never)]`. Inlined, the trace machinery gave a non-failing call of `fn one(n: i64) -> i64 throws` two pushes and a 168-byte frame; now its success path is test, branch, add, store, ret. callgrind, 10^6 calls not inlined: fieldless error 10 -> 6 instructions a call (23.4 M -> 19.4 M), one-word payload 12 -> 7 (31.4 M -> 26.4 M). The new test program builds a project at opt-level 3 and counts the stack instructions on the success path of two `@inline(never)` failing functions with objdump: 4 and 6 before, 0 after.
Part: #1525
Changelog: A call to a failing function that does not fail pays no frame of its own: the throw path is cold and never inlined (ADR-failure-return-1 D1)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: e1d11003766b056c068b339fa2911b7e7e6d28928a55edf493a9e5dcd1dbe512
Pushed: local c1275b629ec9e5b7e89c6422c0dde3e29b16afc2
