1. **Time:** the waits dominated: the direct compiler-package check (about 4 min) and the `unproved.nika --check` rerun (about 15 min). Few turns were lost.
2. **Lookups:** the `unproved` output was empty, so I had to read `scripts/unproved.nika`, then `dmesg` and the cgroup limit, to find the OOM kill.
3. **Checks:** `range_spelling`, the edited test program, `unproved --check` and pre-push were needed. The first direct `nikaia check` was mostly wasted, since it dumped 2 MB of expected refusals and the full `--check` had to run anyway.
4. **Brief change:** add to the QA template: "A step that is red with empty output: run `dmesg | grep -i 'killed process'` first."
5. **Lacked:** `knowledge: Core | A check step that fails with empty stderr was likely OOM-killed by the memory cgroup, which dmesg shows.`
6. Fact: Core | A `for` head in any `.nika` of the tree writes `0..<n`; `a..b` needs `// the end included`, or `range_spelling` is red.
   Fact: Core | `nikaia check` on `crates/nikaia-compiler/src` alone exits 1 with about 2 MB of expected NK1313 refusals, so judge it with `scripts/unproved.nika -- --check`, not by its exit code.
7. Fact: CI and caches | `scripts/unproved.nika -- --check` peaks at about 3 GB in one `nikaia` process (2,982,804 kB, 2026-12-27, 65fcede5), under a cgroup limit of 14.3 GB.
   Fact: CI and caches | The merge check runs `unproved` beside clippy, `logic-sound` and the perf gate, and its `nikaia` process was OOM-killed there (2026-12-27, 65fcede5).
