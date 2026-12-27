1. **Most time:** waiting on builds. I started the `lower-std` cycle five times and stopped three of those early, because of formatter noise in `check_references.nika` and because I kept adding shapes after starting. Killing the script also left its `lower-std` child running twice, which I had to trace and kill. Pre-push took over 10 minutes.
2. **Looked up:** how `read_only_views` / `CheckReadOnlyView` (#3883) already refuses changes through a `let mut` view; Part I 3.4 (an arm that changes a part takes it); ADR-views-v5 D3, D18 and D33; how `check_core_flow_match` decides that an arm binds by reference.
3. **Checks:** about 45 probes on the old and new binaries, two full cycles, a fixpoint run, clippy, 377 filtered tests with both settings, and pre-push (1,210 expectation tests). Wasted: the three stopped cycles, and a second clippy run because `head` had cut off the first one's output.
4. **One change:** `builder.md` should give the cycle as a script that stops its children when it is stopped, and say to run `fmt` on a scratch copy before the first cycle.
5. **Issue lacked:**
   - `rules-gap`: it named two failing forms; assignment, methods, nested matches, `self`, `for` elements and `get` failed the same way, and no rule asks for sibling forms when the cause is only suspected.
   - `knowledge: Lowering and lower-std | A change through a name that views an unchangeable place is refused through flow.read_only_views, which a_changed_binding_says_mut reads, so a new kind of view is recorded there.`
6. **Traps:**
   - Fact: Core | Stopping a background cycle script leaves its `lower-std` child running with parent 1, so check `pgrep -af lower-std` and the process's CLAUDE_CODE_SESSION_ID before killing it and starting the next cycle.
   - Fact: Core | `nikaia fmt` on a compiler `.nika` can also re-indent old broken `if` heads, so format a scratch copy and take over only your own hunks.
   - Fact: Lowering and lower-std | A `match` arm's part is bound `mut` only if the change was recorded with `a_change_noted`, so every new way to change a part must call it.
7. Fact: none
