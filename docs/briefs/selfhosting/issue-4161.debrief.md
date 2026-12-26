1. **Most turns and time:** the `lower-std` cycles. The first one re-proved `std` (about 40+ minutes of waiting), and it ended in a build error. A trait method's plain parameter is only lent, so `keep_facts(facts: CheckFacts)` lowered to `&CheckFacts`. Redesigning the host and running the cycle again cost a second long round. The defect (a dependency built at the program's `unproved-checks`) needed tracing through `lower_member` and `wrapper_lower`.
2. **Looked up that the brief could have handed me:**
   - how a host trait lowers its parameters (lent, ADR-277 D17);
   - that `?? return` is the shape that works for a `ref` return from several sources;
   - where a dependency's settings are made (`lower_member` `at != 0`, `settings_env`, `wrapper_lower`);
   - the Part III sentence on `unproved-checks` (its "D27" names no ADR I could find);
   - that `dump_accepted` reads the final findings (#705).
3. **Checks run:** builds, `lower-std` fixpoints, the new test and the touched compiler tests, tests for the NK1300/NK2302/NK1334/NK1335/NK1336/NK1102 codes, `it -- keep from_`, the `check::`/`project::` unit tests, clippy, fmt, pre-push. Wasted: the first cycle's build (the trait signature mismatch) and the `check::` unit filter, which matched 0 tests.
4. **One change that would save the most:** builder.md should say that a host trait's parameters lower as borrows (`&T`), so ownership cannot be handed to the host through one; a host keeps what it needs itself.
5. **What the issue lacked:**
   - `wrong I4a`: item 2 assumed a dependency's units are checked under their package name. `lower_member` and the rustc wrapper lower it as a program of its own, so the new test could not pass without fixing that.
   - `wrong I8`: "`check_against_in` calls nothing after `walked` but `dump_accepted`" conflicts with #705's dump of accepted programs. I kept one `finish` call and reported `Result: done` with a Deviation. Strictly, that Done-when point does not hold. I also put the defect fix in the same commit as items 1–3 instead of its own commit.
   - `knowledge: Lowering | a plain non-Copy parameter of a host trait method lowers to `&T`; a `mut` parameter lowers to `&mut T`.`
6. **Traps:**
   - `Fact: Lowering | a host trait method cannot take ownership of a value: its parameter lowers to `&T`, so keep the value host-side and expose a method that uses it.`
   - `Fact: Core | a dependency is lowered as its own program (`lower_member` `at != 0`, and the rustc wrapper per crate); a setting meant only for the package built must be reset there too.`
   - `Fact: Core | `check_against_in`'s `dump_accepted` needs the final findings; any step moved out of it must still run before the dump.`
7. `Fact: none` (no topic section named, nothing measured).
