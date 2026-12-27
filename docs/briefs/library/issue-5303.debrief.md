1. **Most time:** two full cycles (`lower-std`, build, tests), because the shared handle's separate cause in `sharing.nika` only showed after the first build. I had probed that shape beforehand, but didn't compare its lowered Rust. A pre-push red on NK1233 cost another round.
2. **Looked up:** which commit fixed the issue's own probe (51c9bb4ab9), how the plain call writes its arguments (`emit_core_args`), where `Rc` or `Arc` is chosen (`sharing.nika`), and how the warnings census treats expected warnings.
3. **Checks:** both cycles, 460 filtered tests at both settings, fixpoint, clippy, `unproved` and pre-push. Wasted: one `warnings.nika` run over the compiler sources (past 120 s) and the first pre-push, red on warnings that a `.stderr` would have pinned. I also ran `fmt` on `sharing.nika`, which added unrelated hunks I had to take out.
4. **One change:** in `builder.md`, say "for a call form that fails, diff the lowered `.rs` of the failing and the working spelling for every shape before the first build". That would have saved one cycle.
5. **Issue lacked:**
   - `wrong I7`: the missing `&` was already fixed on `develop`; the function named was right, but the shapes still failing were `mut`, optional and shared arguments.
   - `broke I7`: the cause was not run in its other forms (`mut`, `T?`, `Shared`, a generic without a field walk).
   - `knowledge: Lowering and lower-std | sharing.nika decides Rc or Arc from the callee's name, so a call form it cannot name forces the handle atomic and rustc reports "expected Shared[Q], found Shared[Q]".`
6. **Traps:**
   - Fact: Core | A test program that draws a warning on purpose needs a `.stderr` (`nikaia test --bless-stderr --filter NAME`), or pre-push's `warnings` step is red.
   - Fact: Lowering and lower-std | NK1343 with the same `Shared[T]` as expected and found means `Rc` against `Arc`: diff the lowered `.rs` with the working spelling, then read `call_path` and `filled_callee` in `sharing.nika`.
   - Fact: Lowering and lower-std | A special call form in `emit_core_args.nika` should write its arguments through `emit_core_args` with `takes_a_handle_at`, never with its own `emit_expr` loop, which misses `&mut`, `Some` and handle copies.
7. Fact: none
