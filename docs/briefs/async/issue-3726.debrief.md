1. **Most cost:** three build cycles of about 5–10 minutes each. The issue's probe failed for three separate reasons, and I found each only after the previous build. The third reason was a fits-check bypass for open integers. A wider probe matrix before the first build, including other handler value types (integer, bool) beside `T?` and `T`, would have caught it.
2. **Looked up:** how an `if` arm beside `null` gets `Some` (`some_tails` / `some_at_the_tails` in `check_texts.nika`). Also the NK1253 spec row, the declaration of `io::IoError::NotText(io::BadText)` in `std.contracts`, and `open_integer_fits` in `ty.nika`. The brief could have named `some_tails` as the model to reuse.
3. **Checks:**
   - **Run:** the probes; two neighbour shapes on `$NIKAIA_OLD` (the integer handler beside `String`, the async known test); `nikaia test --known`; `--filter catch` and `--filter variant`; pre-push including `expectations`; `cargo clippy -p nikaia-std --features compiler`.
   - **Not run as written:** I did not run `cargo clippy --all-targets -- -D warnings` across the workspace. In cycles 2 and 3 the first `lower-std` used my draft `target/fast`, not `$NIKAIA_OLD` as the rule says.
   - **Wasted:** the md5 fixpoint checks, since nothing moved.
4. **Builder.md change:** "when a probe's error is NK1343, vary the handler or arm value type (literal, open integer, nullable) before the first build". That would have saved one cycle.
5. **What the issue lacked:**
   - `broke I5`: the expected output ("hello ada") was for a program that is itself invalid by the spec. A bare `io::IoError::NotText` must be NK1253, since Part I 3.4 says a pattern names every part.
   - `wrong I7`: the suspected cause, `nullable_catches` in `emit_core_flow.nika`, was wrong. The checker (`check_core_flow.nika`) records no wrap fact for a plain `T` beside `T?`.
   - `rules-gap`: a Found that carries two NK1343 notes should be split into one Found per note.
6. Fact: Core | A probe whose NK1343 shows two rustc notes has two causes; trace each note separately before the first build.
   Fact: Lowering and lower-std | Checker facts that key a variant by path must join every segment, since `std` variants have three (`io::IoError::NotText`), and a `path.len() != 2` guard silently skips them.
   Fact: Probes | An open integer (`Ty::OpenInteger`) passes `is_open()`, so a `value.is_open() ||` shortcut also skips the type check for an integer literal; use `is_unknown()` and let `fits` judge it.
7. Fact: none
   - I named no topic section and measured no figures.
   - I did not post a comment on #3726, and the report has no `Comment:` line.
