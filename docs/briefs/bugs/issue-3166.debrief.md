1. **Most turns:** the cause had two layers. My first views fix (a `rsrc_position` check after `field_type`) did nothing: the early return for a root parameter fires first, and `unit.fields` does not hold std types. Once the views part worked, rustc refused the signature (NK1343, missing lifetime) because elision can't place `Match<'s>`. That needed a second fix in `emit_function.nika`. Each layer cost a full lower-std/build cycle.
2. **Looked up:** the `text::Match` fields and that it copies (`std.contracts`), `Match<'s>` in `regex.rs`, ADR-text-positions-v3 D1/D3/D10, and the `lowered_views` / `source_at` lifetime logic in `emit_function.nika`. The brief could have named the ADR and the `rsrc_field` and `lowered_views` sites.
3. **Checks:** the old-binary run of the test (NK2302, so it fails before the fix), probes p/t/c2/d/m2/f, the touched filters (position 24, match 70), the fixpoint md5, clippy, fmt, pre-push, and the dry run. Wasted: the build with the first views fix, which had no effect.
   - **A flaw in my report:** the `Found:` line says "on HEAD and on the old binary". That only holds for the `text::Match?` form (n1). I ran the `text::Pos?` form (n2) on HEAD only. I also did not check whether that refusal is meant by design.
4. **One change:** builder.md should say that a by-value std type with a hidden lifetime (`Match<'s>`) also has to be counted in the signature's lifetime choice (`lowered_views`). That trap only shows up after the checker fix.
5. **What the issue lacked:**
   - `broke I7`: the suspected cause (emit_types knows only the package's structs) came with no check to settle it. It was true, but sat behind a first cause in views.nika (`rsrc_field` takes a std type's Pos field as a view of the by-value Match).
   - `knowledge: Lowering | a std type with a lifetime below the language (text::Match = Match<'s>) taken by value breaks Rust's lifetime elision beside a text parameter.`
6. Facts:
   - `Fact: Core | scripts/probe.nika --file refuses a scratchpad path; run probes with target/fast/nikaia run FILE from the scratch directory instead.`
   - `Fact: Lowering | carries_a_view (emit_types.nika) knows only the package's own view-holding structs, not std types like text::Match, so their lifetimes need separate handling in emit_function.nika (lowered_views).`
   - `Fact: Slices | views.nika rsrc_field returns early for a root parameter before field_type, and unit.fields holds no std types; a check on a std field goes before that return, via asked.library.types.`
7. `Fact: none`
