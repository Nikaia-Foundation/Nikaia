Result: done
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_untyped_number_is_turned_by_a_count_of_any_integer_type.nika tests/compiler/tests/an_untyped_number_is_turned_by_a_count_of_any_integer_type.stdout
Commit: A rotation or wrapping shift of an untyped number takes a count of any integer type (Part I 7.1)
Body: The issue itself is the commit before, "An untyped number's method is the one of its argument's integer type (ADR-285 D2)": once a call's arguments are checked, an argument of another integer type switches the call to that type's ledger entry, its result too. It also ends a false NK1200 on `(s + n).wrapping_add(x)` with `n: i64`, `x: u8`. This commit is a second defect in the same area: `s.rotate_left(x)` of an untyped `s` with `x: u8`, or a count of `-1`, was NK1343, since the emitter converts the count only where it knows the receiver's type; the call now waits for the number's type as `widening_mul`, `min` and `max` do (open_wides in check_core_method.nika).
Fixes: #4126
Tests: both new programs failed on $NIKAIA_OLD and pass; the first was the known defect, moved by `nikaia test --known`; its expected output was corrected on two lines after its commit (`0 - 5` in u64 is 18446744073709551611, `widening_mul` hands back the low half first), checked against typed numbers. `nikaia test --filter` number, open_, rotat, shift, checked_, clamp, overflow, integer green; clippy green; pre-push green with 1087 expectations; lower-std at its fixpoint.
Gate: green
Deviation: none
Found: A method of an untyped number that hands back the number's type inside a `T?` or a tuple does not ask the number for the type its result is used as: `fn main() throws { let s = 3\n let r: i64? = s.checked_add(4)\n println(r ?? 0) }` gives NK1343 "mismatched types ... Expected enum `Option<i64>` found enum `Option<i32>`" (expected 7); `fn main() throws { let s = 3\n let y: i64 = 4000000000\n println(s.checked_add(4) ?? y) }` gives NK1343 "mismatched types" (expected 7); `fn main() throws { let s = 3\n let (v, o) = s.overflowing_add(4)\n let y: i64 = v\n println(f"{y} {o}") }` gives NK1343 "You can convert an `i32` to an `i64`" (expected `7 false`); `fn main() throws { let s = 3\n let (v, o) = s.widening_mul(4)\n let y: i64 = o\n println(f"{y} {v}") }` gives the same NK1343 (expected `0 12`). ADR-285 D24 says an annotated `let` and a typed operand ask. Run with `nikaia run FILE` on this commit's build. Traced: the open-number branch of check_core_call_on (crates/nikaia-compiler/src/check_core_call_on.nika, "A method of an open number is the method of an integer") keeps only a result that is the bare integer open; `i64?` and `(i64, bool)` are returned as `i64`'s, so the use matches and the number, asked by nothing, is written as `i32`.
Needs: none
Changelog: An untyped number is rotated and shifted by a count of any integer type (`s.rotate_left(x)` with `x: u8`, `s.wrapping_shl(-1)`), as a typed one is, instead of an internal compiler error (NK1343).
Issue: complete
Owner: none
Friction: `nikaia fmt` on check_core_method.nika still reflows about 25 old blocks (#4100), so the file had to be put back and the hunk applied again; I ran one `cp FILE /dev/null` against the rule, and /dev/null was checked right after and is still the character device.
Disk freed: none; project-tests cache 3.3G, 14G free on /; new entries over 100 MB: none
Reviewed: afbe388c0b644689f1b2bea5e02393ffe9744162e92cb0eecc1c5f292f6f9eac
Pushed: local 147a51d1ae18447d537aa4e0edc46f2fd3acf8f1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
