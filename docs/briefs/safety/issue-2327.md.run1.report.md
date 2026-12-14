Result: blocked
Body: Nikaia has no path form of a method call for any type: `P::get(p)` on a user `struct P { x: i64 }` with `fn get(self) -> i64`, and `String::len(s)`, draw the same NK1101 "`P::get` takes 0 arguments, but you passed 1" as `fs::Root::path(tmp)` and `fs::Root::join(tmp, "d")`; nothing in Part I-III or an ADR decides that form; Part III 17 (30-nikaia-tooling.md:1428) writes `root.path()`, which works; only ADR-raw-sinks-1 D12 (line 261) writes `Root::path(root)`; nothing committed, since whether to accept the form or reword D12 is the decision
Pushed: none
Tests: probes on target/fast/nikaia built from HEAD c28b13d90 (fs::Root::path returns fs::Path); no test run, nothing changed
Gate: green
Deviation: none
Found: Nikaia has no path form of a method call `T::m(x)` for any type, no decision yet: `use std::fs` `fn main() throws { let tmp = fs::scratch(); println(f"{fs::Root::path(tmp)}") }` NK1101 "`fs::Root::path` takes 0 arguments, but you passed 1"; `struct P { x: i64 }` `impl P { fn get(self) -> i64 { self.x } }` `fn main() throws { println(P::get(P { x: 3 })) }` NK1101; `fn main() throws { println(String::len("abc")) }` NK1101; ADR-raw-sinks-1 D12 line 261 writes `Root::path(root)` while Part III 17 writes `root.path()`; either accept `T::m(x)` like `x.m()` (the arity check is check_arguments in check_arguments.nika, traced) or refuse it and reword D12 to `root.path()`
Found: The checker accepts a path call of a method with no receiver at all, and rustc refuses the code it becomes (NK1343 internal compiler error): `use std::fs` `fn main() throws { let tmp = fs::scratch(); println(f"{fs::Root::path()}") }` gives NK1343 "no variant, associated function, or constant named `path` found for enum `Root`"; `struct P { x: i64 }` `impl P { fn get(self) -> i64 { self.x } }` `fn main() throws { println(P::get()) }` NK1343 "this function takes 1 argument but 0 arguments were supplied"; `fn main() throws { println(String::len()) }` NK1343 "the associated function or constant `len` exists for struct `Text`"; it should be refused with an NK code, never reach rustc; the NK1101 help in check_arguments (check_arguments.nika:214, traced) even suggests `fs::Root::path()`; the arity check skips a `self` receiver for a path call (check_arguments compares `call_arguments(signature)`, which leave out `self`, suspected); which refusal is right waits for the decision on `T::m(x)`, no decision yet
Needs: supervisor decision: is `T::m(x)` a call of the method `m` with `x` as its receiver (accept it, as ADR-raw-sinks-1 D12 writes `Root::path(root)`), or absent (refuse it with a message naming `x.m()`, and reword D12)
Changelog: none
Issue: wrong I7: the suspected cause (the emit_core_calls mapping of fs::Root::join/path declared only as a method) is not it: no method of any type, user `P::get(p)` or `String::len(s)`, is accepted as a path call, so the gap is the language form, not the Root mapping; broke I6: the expected result rests on ADR prose that Part III 17 does not share, so it needed a decision, not a ready label
Owner: none
Comment: #2326 ADR-raw-sinks-1 D12 writes `Root::path(root)`, a path form of a method call no type accepts today (#2327 is blocked on that decision); Part III 17 writes `root.path()`
Friction: none
Disk freed: none; target/nikaia-project-tests 837M, / 20G available of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #2336, #2337
