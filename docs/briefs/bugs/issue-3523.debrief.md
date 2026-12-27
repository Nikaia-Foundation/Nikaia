1. **Most time.** Finding out which `fn(T)` signatures legitimately take a `fn(mut v)` lambda: std `Locked::update` (a door), `net::Listener::serve` (owned connection), `entry().and_modify`. I had to grep std.contracts and the callers of `check_core_args_lambda` to scope the new refusal with `declared_here || callee == null`. Most of the wall time went to the build cycle (about 15 min) and the test and `pre-push` runs.
2. **Looked up.**
   - `probe.nika --file` only takes a path below the working directory, so `/tmp` is refused.
   - How a refusal test records its `.stderr`: `--bless` wrote nothing, so I copied `nikaia check` output.
   - Where std signatures say `fn(T)` but hand the value over mutably or owned.
3. **Checks.** Run: the issue's probe and its reverse, a kept variant, the cycle, the new test before and after, eight related filters, `nikaia check` over every test with a `fn(mut` lambda, `cargo check`, `pre-push`. Wasted: none really. I had to run the three red tests on `$NIKAIA_OLD` to clear them; that was needed, but costly.
4. **One change to builder.md:** say that a refusal test's `.stderr` is written by hand from `nikaia check FILE`, because `nikaia test --bless` does not create it.
5. **What the issue lacked.**
   - `rules-gap`: the decision says "refused", but not whether std's `fn(T)` signatures (lock `update`, `serve`), whose blocks take `mut`, are covered. A scope line would have saved the search.
   - `knowledge: Probes | scripts/probe.nika --file refuses a path outside the working directory; copy the probe under target/.`
6. **Traps:**
   - Fact: Probes | `scripts/probe.nika --file` takes only a relative path below the checkout (put probes in `target/<brief>/`), not the scratchpad in /tmp.
   - Fact: Core | `nikaia test --filter NAME --bless` does not write a missing `.stderr` for a refusal test; write it from `nikaia check tests/NAME.nika > tests/NAME.stderr` run inside `tests/compiler`.
   - Fact: Core | On 2026-12-20 at HEAD 6bdfb8563, `pre-push`'s expectations step was red on `a_moving_field_taken_out_of_a_parameter_still_keeps_it` and `let_moved_read_again`, and `a_rejected_loop_guess_leaves_no_entry` failed, all red on `$NIKAIA_OLD` too.
7. **Work area:**
   - Fact: Checker lambdas | `check_core_args_lambda_says_mut` (check_core_args.nika) compares a lambda's `mut` parameters with the function type both ways; std callees (`declared_here` false, callee set) are left out, because `Locked::update` and `net::Listener::serve` are written `fn(T)` yet take `fn(mut v)` (commit 9832c489, 2026-12-20).
