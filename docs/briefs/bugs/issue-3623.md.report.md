Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_untyped_number_takes_its_type_from_a_method_argument.nika tests/compiler/tests/an_untyped_number_takes_its_type_from_a_method_argument.stdout
Commit: An untyped number takes its type from an argument of its own method (ADR-285 D2)
Body: A method on an open number is checked as i64's (#629 D-2); its arguments in parameters of the receiver's own type now ask the receiver's open numbers for their type and join them, as `sum + x` does, in check_core_call_on_open_self_args. A commit before it, "check_core_call_on.nika in fmt's style", formats that file alone (HEAD's copy was not in fmt's style).
Fixes: #3623
Tests: new an_untyped_number_takes_its_type_from_a_method_argument (both settings ok; its three lines all NK1343 on $NIKAIA_OLD 3e3e8fd84); --filter open_number 18, untyped_number 2, method_on_an_async 1, hull 5 passed; pre-push green incl. expectations (947 tests); issue probe prints 5
Gate: green
Deviation: none
Found: An open number whose method is given another integer type is still lowered against i64: `fn main() throws { let sum = 0\n let x: u8 = 5\n let y = sum.wrapping_add(x)\n println(y) }` gives NK1343 "mismatched types" (lowered `let sum: u8 = 0; sum.wrapping_add(i64::from(x))`), and with `x: u64` NK1102 "`i64::wrapping_add` expects `i64` here, but you're passing `u64`"; expected: `sum` takes `u8`/`u64` from that use (ADR-285 D2) and prints 5. Traced: the open-number branch of check_core_call_on (crates/nikaia-compiler/src/check_core_call_on.nika, "A method of an open number is the method of an integer") checks the call as `i64`'s before the argument's type is known, so the argument is widened (facts.wrapped) or refused against i64.
Needs: none
Changelog: An untyped number whose method is given an `i64` (`sum.wrapping_add(x)`) takes `i64` from that use, as `sum + x` does, instead of being lowered as `i32` (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: target/fast/nikaia's fmt and $NIKAIA_OLD's both reformatted the whole check_core_call_on.nika at HEAD (multi-line `if` conditions' bodies), so a format-only commit came first; check_core_ops.nika has the same 257-line fmt drift.
Disk freed: none (cache 560M, disk 45G free, no new entry over 100 MB)
Reviewed: 515de0a1a0a2b63d61e342368903e9cdf04daed904e788f7545cfbb885193b77
Pushed: local 819a68246eb7996b3499047bd80a049ab570da3c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
