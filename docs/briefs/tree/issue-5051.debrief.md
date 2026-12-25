1. **Most time:** four full `lower-std`/build cycles where two would have done. One fixed two `Here` literals without the new field. One was lost to running `fmt` on all of `views.nika`, then a script that wrote to the wrong file. Two came from guessing how the ledger records `self`.
2. **Looked up:** how `views.nika` decides that a local struct stays local (`views_a_local_struct`, `struct_handed_back`, `read_by_free`), and how a contract records a `ref mut self` receiver.
3. **Checks:** 16 probe shapes, `--known`, 721 filtered tests at both settings, 86 `it` tests, clippy, pre-push and the fixpoint. The first clippy run was wasted because `head` cut off its result. The `--bless` run without `--bless-stderr` was wasted too.
4. **One change:** in `builder.md`, replace "`nikaia fmt` every changed `.nika`" with "format a scratch copy and take over only your own hunks" for files not yet in `fmt`'s style. The Core facts say so, but the short rule is the one I followed.
5. **What the issue lacked:**
   - `broke I7`: it says "Cause unknown", with no file or function, though the refusal comes from one walk in `views.nika`.
   - `broke I5a`: the probe is one program with a known output, but no known defect was filed with it.
   - `broke I7`: the neighbouring shapes weren't run (a method that only reads, a literal argument, a named option); all failed for the same cause.
6. **Traps:**
   - `Fact: Lowering and lower-std | In a FnContract, "ref mut self" is in "mutates", not in "signature.mutable", and the type of "self" is written as a view, so "rsrc_ty_holds_view" on it is always true.`
   - `Fact: Core | "nikaia fmt" on "crates/nikaia-compiler/src/views.nika" reformats about 20 places you did not touch (2026-12-24, ebb752642f), so format a scratch copy and take over only your hunks.`
   - `Fact: Lowering and lower-std | A new field on "Here" in "views.nika" must be added to three literals: in "scan", "rsrc_function" and "places_of".`
7. **Same work area:**
   - `Fact: Views and NK2302 | "Walk.field" stores of a local struct are decided in "views.nika" by "views_a_local_struct", which counts reads through "struct_handed_back" and "lent_to_methods".`
   - `Fact: Views and NK2302 | "read_by_the_method" knows a receiver's type only for "self", a parameter, or a "let" with a struct literal or written type; any other receiver falls back on every method of that name (2026-12-24, a51f8b03).`
