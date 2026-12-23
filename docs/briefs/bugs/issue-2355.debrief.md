1. **Most turns:** finding out what `cli::args()` returns. My first grep looked for `*.contracts` under `crates/nikaia-std/src/`, but the file is `crates/nikaia-std/std.contracts`, so that took two extra turns. Mixing up I3/I6 cost one more. The run was short overall, about 12 turns.
2. **Looked up:** the signature of `cli::args` (a `cli::Args` iterator, not a list) in `std.contracts`, and the `Args` methods in `cli.rs`. A one-line `where.nika -- cli::args` result in the brief would have answered it.
3. **Checks:** the probe matrix on `$NIKAIA_OLD` decided the run: the index as an argument, as a `let`, as a call argument, straight on `cli::args()`, then `for` and `nth`. The probes written with `List<String>`/`[String]` types were wasted, since neither is the list syntax. I did no build, rightly.
4. **Change that saves most:** builder.md should say to check first what type the receiver really has (its `std.contracts` signature) whenever an issue calls a std result "a list" or "a map".
5. **What the issue lacked:**
   - `wrong I7`: it calls `cli::args()` a `List<String>`; it returns `cli::Args`.
   - `wrong I4a`: it says `let x = args[1]; println(x)` is checked; it draws NK1245 too.
   - `wrong I6`: "none needed", but indexing `Args` is undecided.
   - `knowledge: Core | std's signatures are in crates/nikaia-std/std.contracts, at the crate root, not under src/.`
6. **Traps:**
   - `Fact: Core | cli::args() returns cli::Args (an iterator with nth -> String?, len, is_empty), not a list: an index on it draws NK1245.`
   - `Fact: Core | Nikaia has no `[T]` or `List<T>` type spelling in a signature; look up the list type with scripts/syntax.nika -- list before writing a probe with one.`
7. `Fact: none`
