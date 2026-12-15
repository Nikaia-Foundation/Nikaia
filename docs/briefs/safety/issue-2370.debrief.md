1. **Most time:** two compile-and-lower cycles plus the fixpoint rebuilds, about 10 minutes each, and reruns of the NK1308-related tests. Reading the code was cheap because the issue named `raw_sink_guarded`.
2. **Looked up:** the text of ADR-raw-sinks-1 D14 (whether the clean part must come before the name), the fields of `ProverScope` and its `rebind`/`blind`, and that `path_of` does not read through `.clone()`. The brief could have quoted D14's "Joined to a part that is not outside" paragraph.
3. **Checks:** probe matrix on the new HEAD binary (useful, it found the `.clone()` and `f"{k}/x"` shapes), fails-before runs, an NK1308-filtered test loop, clippy, pre-push, fixpoint. Wasted: rerunning the three red tests on the old binary, needed only because nothing marks them red on `develop`. Clippy after a change to lowered files only was probably redundant.
4. **Brief change:** a list of tests known to be red on `develop`, kept by the driver and given to each brief. That would save the old-binary rerun of each red test.
5. **Issue:**
   - `broke I5`: the issue had no expected output for the `.clone()` form. It used `kept.clone()`, which hid a second cause: guards are not read through `.clone()`.
   - `rules-gap`: no rule asks the probe to vary the sink's argument form (bare name, `.clone()`, hole in a path), which would have shown both causes at once.
   - The I7 suspicion was right.
6. **Facts:**
   - Fact: Scripts | `commit.nika` commits only the listed `Files:`, so a re-blessed `.stdout` beside a test's `.stderr` must be listed too, or it is left out of the commit.
   - Fact: Probes | `nikaia run scripts/probe.nika` cuts output at 60 lines, so a probe with many warnings hides its error; run `target/fast/nikaia check F.nika` in the scratchpad and grep `^(warning|error)|-->`.
   - Fact: Core | a new test program with an expected `.stderr` needs an empty `.stderr` file created before `--bless`, or bless writes only the `.stdout`.
