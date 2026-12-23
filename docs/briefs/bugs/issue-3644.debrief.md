1. **Most cost:** finding where an untyped literal gets its type and suffix. I followed `a_literal_beside_fits`, then `unsigned_literals`, then `check_numbers2`, `check_numbers3` and `check_numbers5`, and only then found `check_core_ops_literal_beside` and `number_asked`. That was about 8 turns. The one build cycle (about 10 minutes) and the expectations step in pre-push were the longest waits.
2. **Looked up:** how a literal is typed beside a typed operand (`check_core_ops_literal_beside`, `number_asked`, `a_literal_beside_fits`). Also the ledger entry format, where `u32 *` means "`*` after a `u32`". A pointer to `check_core_ops_binary` would have saved most of the search.
3. **Checks:** probes on `$NIKAIA_OLD` (11 shapes), one build cycle and the fixpoint build, `test --known`, six filtered test runs, fmt, clippy and pre-push. Partly wasted: the `ledger` and `literal` filters were broad and slow, and they brought up two failures that were not mine. Running fmt on whole files only showed old-style `if` diffs outside my hunks.
4. **One change:** the brief should give the probe of the binary operator next to a typed `u32` name (`x * 5000000000` is refused, `x * 4000000000` gets the `u32` suffix). That contrast points straight at the code path that was missing for library types.
5. **What the issue lacked:**
   - `wrong I7`: the Found says "the literal does not fit `* u32`", but 4000000000 does fit a `u32`. The real defect was the literal being typed `i64`; a literal above `u32` being accepted was a second defect of the same cause.
   - `broke I5`: the Found gives no expected output, neither the `u32` suffix nor the NK1116 text.
   - `knowledge: Core | A literal's type beside an operand is set in check_core_ops_binary through check_core_ops_literal_beside (unsigned suffix), number_asked (open names) and a_literal_beside_fits (NK1116).`
6. Traps for the next builder:
   - `Fact: Core | nikaia test --known moves passing known tests into tests/ as untracked files; to commit the known test first, move them back, commit, then git mv them, listing both paths in Files:.`
   - `Fact: Probes | A literal that fits a u32 but not an i32 (4000000000) shows whether the literal got its operand's type; a smaller literal hides it, because Rust infers the type.`
7. Fact: none
