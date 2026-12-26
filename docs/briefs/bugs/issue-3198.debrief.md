1. **Most turns:** writing neighbour probes, which kept hitting checker refusals unrelated to the bug: NK1156 for `use ...::HashMap`, NK1245 for `Vec[String]()`, NK1136 for a typed `let (a, b)`. After that, tracing the `let s = "v"` shape through `text_tiers.nika` (about 12k lines) before I set it aside as a Found.
2. **Looked up:** that `send`'s `value: ?` is open on purpose (ADR-149 D1, `check_core_call_on_sent`), and that `check_core_call_on_now_expected` is where a map fills in its open parameters. The brief could have named both. `probe.nika --file` refuses a path outside the checkout, so I ran probes directly.
3. **Checks run:** probe matrix, one build cycle, the new test on both binaries, the 30 `.send(` tests, fmt, clippy, pre-push, dry-run. None was wasted. The 30-test loop was broad but cheap.
4. **One change:** a probe-writing facts line: tuple `let`s take no type; a typed constructor is `let x: T = T()`; `use` names modules only.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, "the text-tier pass leaves the literal unconverted", is wrong for the literal. The cause is the checker: the open `?` parameter meant `text_literal` was never asked. The tier pass is the cause only for a literal-bound local.
   - `knowledge: Probes | a std method whose contract parameter is ? gets no expected type, so text literals handed to it stay &str unless check_core_call_on_now_expected fills it in`.
6. Facts:
   - `Fact: Probes | probe.nika --file only takes a path relative to the checkout; for a scratchpad probe run target/fast/nikaia run F.nika there instead.`
   - `Fact: Probes | a probe writes a typed collection as let v: Vec[String] = Vec(), types a tuple through a single binding then let (a, b) = pair, and imports with use std::collections (a type is never imported).`
7. `Fact: none`
