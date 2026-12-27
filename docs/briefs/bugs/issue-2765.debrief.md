1. **Most turns:** the `lower-std` and build cycles. A third cycle was needed after the new `e ?? ""` arm lowered to a move out of a `ref Vec[String?]` index, and rustc refused it. Second was finding which shapes escaped the check: a bare match arm, a bare `let e = w.m.get(1)`, and `??` over a name.
2. **Looked up:** that the spec's code for this case is NK2305, not the NK2106 the issue names (`30-nikaia-tooling.md`). That `view_changes.nika` already handled the method case (`vc_receiver_lent`) but not free calls. Where `lends_in` / `lends_in_own` live.
3. **Checks run:** the 13-probe matrix on old and new binaries, three cycles, the two new tests on both binaries, the 27 NK2305 tests, `--filter view`, `lend` and `mut`, and pre-push with expectations.
   - Wasted: the first `--bless`, which records no refusal; `--bless-stderr` does.
   - Wasted: `nikaia run` on a test file inside `tests/compiler`, which is refused.
4. **One change:** the brief should say that the fix for "a view beside a `mut` lend" lives in `view_changes.nika`. It should name `vc_receiver_lent` as the method twin to mirror, and say to bless refusals with `--bless-stderr`.
5. **What the issue lacked:**
   - `wrong I5`: it names NK2106 as the analogue, while NK2305 is the spec's code for this exact case.
   - `broke I7`: no traced file or function; the cause was only "checker alias check".
   - `knowledge: Core | nikaia test --bless records only stdout; a refused test program needs --bless-stderr.`
6. Facts:
   - `Fact: Core | A refused test program in tests/compiler is recorded with nikaia test --filter NAME --bless-stderr; --bless leaves it FAILED.`
   - `Fact: Lowering | An arm or let that yields v[j] of a ref Vec[String?] by value lowers to a move rustc refuses (NK1343); bind it with a nested match and name.clone().`
   - `Fact: Core | scripts/probe.nika --file refuses a path outside the repo; run scratch probes with nikaia run X.nika from the scratch directory.`
7. Facts for the work area:
   - `Fact: Views and NK2305 | view_changes.nika: vc_call_at builds VcCall (lent_mut, lent_args, lent_at), vc_view_beside_mut checks free calls, vc_receiver_lent checks methods, vc_got_view gives lent-only views (2026-12-13, 3a78bf14).`
   - `Fact: Views and NK2305 | An arm body that is not a block is now walked as a one-statement block in vc_descend, so bare arms are checked like braced ones (2026-12-13, 3a78bf14).`
