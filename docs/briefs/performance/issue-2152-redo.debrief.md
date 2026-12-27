1. **Most cost:** chasing why the `Peer` probe (a struct holding a `net::Connection`) failed with NK1127. I hunted for a way to keep the generated program before finding its `main.rs` under `~/.cache/nikaia/build-time/comptime/<hash>/`. Only a plain `nikaia run` showed the real rustc error (`Connection: Clone`), and it showed the defect has nothing to do with comptime.
2. **Looked up:**
   - how `comptime_computed` goes from the D2 check to `lowered_alone` / `emit_unit`;
   - that `lowered_alone` emits the whole file with no `without_foreign`;
   - that grammar runs reuse the BuildTime bundle;
   - that `names_in` leaves out type annotations;
   - that `derived_checked` (#2150) caches the checked units.
   The brief could have named all five.
3. **Checks run:** cargo check, lower-std with its fixpoint, the build, the 25 comptime tests and 79 grammar tests (`--both-settings`), the two http it tests, fmt, clippy, the lib tests and pre-push. Wasted: the lib test filter (no tests exist there), and the first cargo check, since it only showed the lower-std errors that a plain lower-std shows first.
4. **One change:** builder.md should say where a comptime's generated `main.rs` lives, and that a plain `nikaia run` of the same file shows the rustc note an NK1127 hides.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks a redo issue to say which code path broke (`lowered_alone` emits net items), though the revert commit had it.
   - `knowledge: Lowering | NK1127 from a comptime hides the rustc error; the source is under ~/.cache/nikaia/build-time/comptime/<hash>/main.rs, and a plain run prints the rustc note.`
   - `knowledge: Core | Grammar runs build against the comptime BuildTime bundle (grammar_run.rs calls comptime_run::bundle), so a bundle change touches them too.`
6. **Traps:**
   - `Fact: Lowering | A struct with a non-Clone std field (net::Connection) gets #[derive(Clone)] and fails in rustc; probe such shapes with a plain run first.`
   - `Fact: Core | In compiler/*.nika, `let m = x.node` over a borrowed loop variable draws NK2106; write `x.node.field` inline.`
