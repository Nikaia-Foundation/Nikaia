Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_view_of_a_method_argument_is_kept_in_its_subject.nika tests/compiler/tests/a_view_of_a_method_argument_is_kept_in_its_subject.stdout
Commit: An argument a method keeps a view of lives as long as its subject
Body: Met beside #5129: `k.remember(f" a{i} ")`, where the method pushes a view of its argument into `self`, was NK1343, while the free function of the same body worked. The buffer plan read a contract's `stores` only for function calls; `stored_method_arguments` (buffers.nika) now asks it for a method call too, the receiver as the first parameter. A local bound to a struct literal records the literal's type, so two types with a method of one name are told apart.
Part: #5129
Tests: new a_view_of_a_method_argument_is_kept_in_its_subject green at both settings, FAILED on the unfixed compiler (NK1343); tests/compiler filters method, kept, view, tether, keep, stored, place, bytes, list, struct green at both settings; `it` modules keeps, lending, views, tether, bytes, stored, contracts, result_source 387 passed; lower-std fixpoint; clippy, fmt, pre-push green. In one earlier `keep` batch many_lists_grown_together_keep_their_length_rules_through_a_recursive_method FAILED once (the settings disagree); it passed in the 3 later batches and alone, its output was not kept and the cause is unknown
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: **An argument a method keeps a view of lives as long as its subject.** `k.remember(f" a{i} ")`, whose body pushes `s.trim()` into `self.names`, compiles, as the free function `remember(k, ..)` already did (ADR-tether-v1 D27).
Issue: complete
Friction: many_lists_grown_together_keep_their_length_rules_through_a_recursive_method failed once in a batch with `the settings disagree` and never again (4 `keep` batches); not reproduced, cause unknown
Disk freed: none; target/nikaia-project-tests 3.3G, 35G free on /; no new cache entry over 100 MB
Reviewed: ecd7edd8f7ab35ccbd1ac89acb7a97e85a5fc38f92c86d90e5e5c8d1d043722b
Pushed: local 8092f0645af563554a7265dc77b006acc43410ff
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
