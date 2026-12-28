1. No single big cost: seven tool calls before the report, no build. Most of it went into finding out whether `(a, b) = v` is a decided form at all, and into about 16 small probes of its shapes.
2. Whether any record covers a tuple as an assignment target (Part I 2.1 and ADR-356 D1 cover only `let`, `for` and parameters), the parser rule (`assign_stmt` in `parser_grammar.nika`), and the checker path (`check_core_stmt_assign` to `check_core_tuple`).
3. The issue's probe on HEAD, the shape probes, and a control (`i = pick(2).0`) that showed the unchecked read. Wasted: one probe with my own syntax slip (`mut all` at a call) and one on non-place targets that stopped at a parse error. No build, `lower-std`, test or pre-push ran, as nothing was edited.
4. In builder.md, *Blocked shows in the first turns*: "before looking for a cause, find the spec section or ADR that allows the probe's form; none means kind 2". That would have put the decision question first.
5. What the issue lacked (I judged by the rule numbers quoted in the brief and issue; I did not open `docs/issues.md` itself):
   - `broke I6`: the expected `1 2` cites no ADR or section, and I found none.
   - `wrong I7`: it names only the move; the prover and the `mut` check miss these writes too. The checker path is traced by reading, the prover's cause (`assigned_root`) is only suspected.
   - `rules-gap`: a Found about an accepted but unspecified form should also be probed against the prover (an index after the write), since a false refusal can hide an unchecked read.
6. Traps:
   - Fact: Core | The parser accepts any `postfix_expr` left of `=`, so a target that parses, such as `(a, b) = v`, is not thereby a specified form; look for its spec section before fixing how it checks.
   - Fact: Probes | For a write form the checker may not know, probe `v[i]` after the write with an out-of-range `i` from a call: exit 0 instead of the index stop means the prover missed the write.
7. For the next builder in this area:
   - Fact: Ledger and bounds proofs | `(i, b) = pick(2)` leaves `v[i]` lowered to `proven::read` with `i` = 100 on a 3-element list (2026-12-26, 5bf528f6f7, run issue-5613); start at `assigned_root` in `bounds_body.nika` (suspected) and the `Stmt::Assign` arm of `bounds_walk.nika`.
   - Fact: Ledger and bounds proofs | `Stmt::Assign` stands on 220 lines of `crates/nikaia-compiler/src/*.nika` (grep, 2026-12-26, 5bf528f6f7), so a rewrite to plain assignments before the checker may be cheaper than teaching each pass the tuple target (not tried).
