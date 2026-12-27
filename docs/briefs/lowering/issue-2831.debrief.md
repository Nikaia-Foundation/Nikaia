1. **Most time:** a 6m20s `lower-std --sysroot` on a scratch copy of HEAD. It was the only way to see what the std tier writes for the issue's probe, and it showed the bug is gone. Two avoidable slips also cost turns: I wrote the probe with `sync` before the result type, and I used `Some`/`None` on a `String?`. I also copied an old commit's `Claude-Session` trailer into my report, so the commit carried the wrong session URL. I fixed it with `git commit --amend --only` (local, unpushed).
2. **Looked up:** the issue names `crates/nikaia-std/src/compiler/check_places.nika`, but the compiler now lives in `crates/nikaia-compiler/src/`. I also had to find the original shape: `let mut help = "…"`, reassigned with an f-string and passed to `check_refusal(…, help: String?)`. It was in the diff of "async: remove overlap, task::scope and spawn", and the issue could have quoted it.
3. **Checks run:**
   - binary freshness against HEAD
   - single-file and two-file-package probes; none failed, but they ruled out the user tier and the cross-file case
   - the scratch `lower-std`
   - the new test under `--both-settings`
   - pre-push
   
   None were wasted. Because nothing reproduced, the new test was never run failing: it is a guard, and the report says so.
4. **One change:** the brief should say "first check that the issue's probe still fails at HEAD, and how". For a `lower-std`-only bug that means `lower-std --sysroot` on a `git archive` copy, so the shared `lowered/` is never touched.
5. **What the issue lacked:**
   - `wrong I7`: the stale path for `check_places.nika`, and a defect that no longer happens at HEAD.
   - `broke I5`: the probe was only described in prose ("`fn takes(h: String?) sync { … }`"), not given as a file that runs. It also had `sync` in the wrong place.
   - `knowledge: Lowering | lower-std --sysroot X/crates on a git-archive copy shows a compiler file's lowered Rust without touching the shared lowered/ (about 6 min on 4 cores).`
6. `Fact: Lowering | To reproduce a lower-std-only defect, git archive HEAD crates packages Cargo.toml Cargo.lock into the scratchpad, edit the .nika there and run lower-std --sysroot COPY/crates (6m20s, 2026-12-19, 30ba84d51).`
   `Fact: Core | A `T?` is matched with `null => …` and the bare name, never `Some`/`None` (NK2704/NK2705), and `sync` follows the result type.`
   `Fact: Core | Copy the Claude-Session trailer from the system reminder, never from an earlier commit.`
7. `Fact: Lowering | Text tiers of a tools package run through text_tiers::refine_with in read_tools_package (crates/nikaia/src/sysroot.rs), the same pass a project uses; at 30ba84d51 an unannotated literal binding passed to String? lowers to &'static str or String::from consistently (2026-12-19).`
