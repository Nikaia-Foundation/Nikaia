1. **Most time:** waiting on cold `lower-std` runs, about 3 minutes each, four in all. The first before-measurement was wasted: my own cargo check and clippy ran beside it, so I re-measured before and after back to back. The `walk-version` pre-push failure came late and cost one more `lower-std` and build cycle.
2. **Looked up:** how the lowering's question must match the ledger pass's (`proven_taken` with `[published, std]` against `[published, own, library]`). That match is why a plain per-layer hash would have broken reuse, and the issue didn't say so. Also the `WALK_VERSION` x/y rule, and which `NIKAIA_LOWER_TIMES` block belongs to which package (the "N of M files" line prints after the package).
3. **Checks run:** cargo check and clippy, a tree `lower-std` for byte-identity, two cold copy measurements with `diff -r`, the 185 bounds tests at `--both-settings`, unit tests, and pre-push twice. Wasted: the contended first before-run, and the tree `lower-std` as an identity check, since other agents' changes and a cold/warm difference in `sv_simplex` cloud it. The copy diff was the real check.
4. **Brief change:** say that any change to `bounds.rs` trips pre-push `walk-version` and needs an x or y raise, plus a `lower-std` cycle. Then raise it in the first cycle.
5. **Issue gaps:**
   - `wrong I4`: *To build* says "the key's value may change … check whether WALK_VERSION must be raised", but pre-push makes a raise mandatory for any `bounds.rs` change.
   - `rules-gap`: the issue never said the ledger pass's question must equal the lowering's merged-ledger question (#4174). Per-layer hashes "combined" would silently break proof reuse.
   - `knowledge: Ledger and bounds proofs | the package the issue calls std is the compiler's 286-file package in lower-std's timing output`.
6. Fact lines:
   - `Fact: Ledger and bounds proofs | A change to crates/nikaia/src/bounds.rs fails pre-push walk-version until WALK_VERSION in bounds_proven.nika is raised (y when kept walks stay true), which needs a lower-std cycle.`
   - `Fact: Lowering and lower-std | A cold lower-std on a git archive HEAD copy (8bd387f62) lowers sv_simplex.rs line 1720 without the proof HEAD's file holds, so judge byte-identity by diffing two cold copies, old against new binary, not the shared tree.`
   - `Fact: Core | Keep cargo and test runs off the machine while a timing measurement runs; one clippy beside a cold lower-std inflated panics 28.2 s to 32.2 s.`
7. Fact lines:
   - `Fact: Ledger and bounds proofs | Measure the ledger phases with NIKAIA_LOWER_TIMES=1, a fresh NIKAIA_LOWER_CACHE_SALT and XDG_CACHE_HOME, and lower-std --sysroot COPY/crates on a git archive copy (about 168 s wall, 4 cores).`
   - `Fact: Ledger and bounds proofs | Compiler package, cold lower-std, 2026-12-20: ledger panics 28.19 s before and 25.07 s after 171d1ce13 (ledger 71.26 s to 68.86 s); places_stored 7.65 s and tether 6.73 s are the next largest ledger phases.`
