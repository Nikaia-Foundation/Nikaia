1. **Most cost.** `nikaia fmt` rewrote about 200 lines of HEAD's `check_core_ops.nika`, `check_arith.nika` and `check_items.nika` that were not mine. I restored the files and re-applied my edits by hand, about 4 turns. Waiting on the background `lower-std` added a few idle turns.
2. **Looked up.** Where the `operators` ledger key is read (`check_items.nika` `library_type_without`, `check_arith.nika`) and where its format is specified (`30-nikaia-tooling.md`, the `operators` row). Also that a `ref String` part becomes an owned `String` with `.clone()`, not `.to_string()` (NK1301/NK1106).
3. **Checks run.**
   - None wasted: the issue's probe on `$NIKAIA_OLD`, a 6-shape probe matrix, the known test and `--known`, the `.stderr` test whose note changed, `lower-std` with old and new binary plus the fixpoint build, clippy on `nikaia-compiler`, `pre-push` with expectations.
   - Partly wasted: the first `nikaia fmt` pass, which I had to undo.
4. **Change that would save the most.** Put this in builder.md: "before `nikaia fmt` on a compiler file, run it on `git show HEAD:` of that file; if HEAD changes, keep only your hunks."
5. **What the issue lacked.**
   - `wrong I5`: the Found says the probe gives NK1103 only for `x`. Today it gives it only for `y` (`c` typed `time::Instant`), and `b` is the one typed unknown.
   - `wrong I7`: it says `c` is typed unknown. In fact `check_core_ops_same` types mixed sides as unknown and same sides as that type, and never reads the ledger's `operators`.
   - `rules-gap`: no rule asks a Found that needs a new contract form (a result type in `operators`) to say whether that form needs a decision.
6. **Traps.**
   - Fact: Core | `check_core_ops.nika`, `check_arith.nika` and `check_items.nika` at HEAD are not in `nikaia fmt`'s style, so formatting one rewrites many lines that are not yours.
   - Fact: Lowering and lower-std | In a compiler `.nika`, an owned `String` from a `Vec[ref String]` element is `parts[i].clone()`; `.to_string()` is NK1301 plus NK1106.
7. **Work area: checker, library operators.**
   - Fact: Checker, library operators | A library operator's result type comes from `arith_library_result` (`check_arith.nika`), called in `check_core_ops_outcome`. The `operators` entries in `std.contracts` are `"op Operand"`, `"Operand op"`, a bare `"op"`, or `"op Operand -> Result"` (52d34a28, 2026-12-19).
   - Fact: Checker, library operators | `x -= y` (`check_core_stmt.nika`) still does not compare the operator's result with the target's type; not checked on 52d34a28.
