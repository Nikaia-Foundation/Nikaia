Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs tests/compiler/tests/an_extend_with_a_whole_bytes_copies_its_bytes.nika tests/compiler/tests/an_extend_with_a_whole_bytes_copies_its_bytes.stdout
Commit: An extend with a whole Bytes copies its bytes, into a list and into a set
Body: Cause: the checker put cuts, written-out lists and arrays into `slice_extends`, but not a whole `Bytes`, so the emitter wrote `extend_in(piece)`, which asks an iterator. A whole `Bytes` or `fs::Mapped` into a list of `u8` (or of elements nothing typed yet) is now one of `slice_extends`, lowered to `extend_from_slice` as the cut is. The same defect in `HashSet[u8]` and `BTreeSet[u8]` (a whole `Bytes` and a cut `b[0..<2]`) is fixed with it, through a new fact `byte_extends`, lowered to `.extend((&b).iter().copied())`. No Rust written by hand.
Fixes: #4743
Tests: New an_extend_with_a_whole_bytes_copies_its_bytes: NK1343 on $NIKAIA_OLD, green now. The issue's probe prints 3 with `--deny-warnings`. `nikaia test --both-settings --filter` extend (22), append (14), bytes (80) green; lower-std fixpoint; cargo fmt; clippy; pre-push green (expectations 1012 tests).
Gate: green
Deviation: none
Found: `Vec[i64].extend` of a list of another number type passes the checker and ends in NK1343. Whole program: `fn main() throws {⏎    let mut v: Vec[i64] = []⏎    let b: Vec[u8] = [1, 2]⏎    v.extend(b)⏎    println(v.len())⏎}` (⏎ is a line break), run with `nikaia run F.nika`, gives NK1343 "the trait bound `List<i64>: Extend<u8>` is not satisfied"; expected the checker's own NK1102 "`Vec::extend` expects elements of `i64` here, but you're passing elements of `u8`", as it gives for elements that are not numbers (ADR-collections-v4 D3). The same NK1343 with `let b = "abc".bytes` for the `let b` line ("`Bytes` is not an iterator"). Traced by reading: `check_core_call_on_extended` (check_core_call_on.nika) returns early where both elements are numbers, leaving them to the literal rules, which do not cover a list that is no literal.
Found: `??` over a `Bytes?` made from `s.bytes` ends in NK1343. Whole program: `fn main() throws {⏎    let o: Bytes? = "de".bytes⏎    let b = o ?? "x".bytes⏎    println(b.len())⏎}` (⏎ is a line break), run with `nikaia run F.nika`, gives NK1343 "the trait bound `Bytes: From<Option<&[u8]>>` is not satisfied"; expected `2`. The same NK1343 with `o ?? "x".bytes` as the argument of `fn f(b: Bytes) -> i64 { b.len() }`, of a `keep b: Bytes` parameter and of `v.extend(..)`. Seen in the lowered code of the `extend` form: the left side is written `nikaia_std::bytes::Bytes::from(o)` with `o` an `Option<&[u8]>`; which function writes it is unknown.
Needs: none
Changelog: Fixed: `extend` of a `Vec[u8]`, a `HashSet[u8]` or a `BTreeSet[u8]` takes a whole `Bytes` or a mapped file, `into.extend(piece)`; it ended in an internal compiler error (NK1343). Into a list the bytes are copied in one run, as `piece[0..<piece.len()]` is.
Issue: complete
Owner: none
Friction: `nikaia fmt` on emit_core_calls.nika rewrites about 1400 lines (#4100), so its diff was left out and the hunk put back by hand.
Disk freed: none; target/nikaia-project-tests 4.8 GB, / 23 GB free, no new cache entry over 100 MB
Reviewed: 1d8a493a436c02174189ebb9a7f1451f952ebb4b85e85c941590e09d8b4cb972
Pushed: local 0e56861c9a755d9fc66e3f7212b2d8fd6f7a5de3
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
