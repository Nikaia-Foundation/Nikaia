1. **What cost the most.** The measurement rig for item 7 took the most turns:
   - `nikaia run` builds at opt-level 0, and `nikaia build` takes no file, so I needed an optimised project.
   - Making the "before" variant needed a rustc shim; my sed treated `&` as the match.
   - The rustc store hits when only a comment changes, so the Rust text itself had to differ.
   - The `0..N` range is inclusive, which threw off the first count.
   
   Second was one wasted build cycle: my first item 8 change never fired, because `late_temporary` records the pushed cut itself as a temporary.
2. **What I looked up.** How to run one test program (`--filter`); how the copying replace lowers its needle (`char_patterns`, #617); and that std `str::replace` has an ASCII byte-for-byte fast path. That last one was the real cause of the 40 % extra cost.
3. **Checks.**
   - Run: two lower-std cycles with the fixpoint check, six touched programs at `--both-settings`, the new test on the old binary (fails there), `it text_tiers::`, the task-block lib tests, clippy, fmt, pre-push, and callgrind and memcheck on four binaries.
   - Wasted: the first cycle, and the char-needle hypothesis. I edited two emitters for it, then reverted them unbuilt; a shim build measured the same 1,968 M.
4. **One change that would save the most.** builder-facts should hold a ready recipe for measuring a lowered loop at opt-level 3: a project manifest, `nikaia build --cpu=x86-64`, and the `gen/<pkg>/<pkg>.rs` path a RUSTC shim can edit.
5. **What the issue lacked.**
   - `rules-gap`: item 7 named no Rust reference variant (char or `&str` pattern, `replace` or a byte loop), so the figures were not comparable at first.
   - `knowledge: Lowering | late_pushed_cut ignores a cut whose own late_temporary marks its source; take the temporaries from before the args are walked.`
6. **Traps for the next builder.**
   - `Fact: Core | nikaia run compiles at opt-level 0; measure with nikaia build in a project with [build.x86_64-linux] opt-level = 3.`
   - `Fact: Core | the rustc store keys on the Rust text, so a comment-only change rebuilds nothing; change code to force a miss.`
   - `Fact: Lowering | the copying replace lowers a one-scalar needle to a char (char_patterns), but the in-place replace_in/replaced emitters pass &"x"; this measured equal (1,968 M vs 1,969 M Ir), so it is cosmetic.`
7. **For the next builder in this area.**
   - `Fact: Text reuse | measure: callgrind on 10^6 × x = x.replace(";", ",") over f"key;value;{i};more;text", built from a project (opt-level 3, --cpu=x86-64): 2026-11-22, ec9d1a1b: 1,341 M Ir and 3,000,041 allocs; copy before 7826b125: 1,405 M; Rust: 1,368 M.`
   - `Fact: Text reuse | key files: task-block/src/text.rs replacen_in and Needle::one_byte; text_tiers.nika late_pushed_cut; check_function.nika given_cut_source.`
