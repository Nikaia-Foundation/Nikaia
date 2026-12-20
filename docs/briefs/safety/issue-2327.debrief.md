1. **What cost the most:** deciding whether the form is a defect or an undecided gap. The probe failed in seconds. The time went into grepping Part I-III and the ADRs for any rule on `Type::method(x)`, and finding that none exists.
2. **What I looked up:** that Part III 17 writes `root.path()` while only ADR-raw-sinks-1 D12 writes `Root::path(root)`. I also looked up where the arity check lives (`check_arguments.nika`, the help text at line 214). The brief could have quoted both spellings side by side.
3. **Checks:** the build from HEAD was needed, because the binary predated the last commit. The issue probe, the neighbour probes (user `P::get(p)`, `String::len(s)`) and the no-value probes (`P::get()`, `fs::Root::path()`) all mattered. One probe was wasted: I wrote `\"` inside an `f"…"` hole.
4. **One change:** the driver should not label a Found `ready` when its "expected" result rests only on ADR prose. It should first grep Part I-III for the same form, and file a mismatch as `decision`.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the Root mapping in `emit_core_calls`, but no type accepts the path form of a method call.
   - `broke I6`: the expected result rests on ADR wording that Part III does not share. The form was never decided, so the issue needed a `decision` label, not `ready`.
   - `knowledge: Probes | a method called through a path (T::m(x)) is not a Nikaia form for any type, and T::m() with no value reaches rustc as NK1343.`
6. **Facts for the next builder:**
   - `Fact: Probes | Nikaia has no path form of a method call (T::m(x)); a Found built on ADR prose that writes one is a decision, not a defect, until the supervisor rules on it.`
   - `Fact: Probes | a string inside an f"…" hole in a probe.nika snippet is written with plain quotes, never \", or the parser refuses it.`
