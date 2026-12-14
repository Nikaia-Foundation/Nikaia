The run ended with nothing committed. The changes to `io.rs` and the new `crates/unsafe/byte-window` crate are still uncommitted. One crate test, `a_closed_window_still_takes_puts_in_up_to_its_end`, fails after my last edit, and I had not yet looked at why. Latest figures (2026-12-14, base a1f077ef8, run lto13):
- **Met:** `big` 497,306 is under the 0.52M target; `text64` 19.60M is under `reftext` 37.6M.
- **88 Ir over:** `bytes64` 18,603,733 against the reference 18,603,645.
- **Regressed:** `fmt64` 411.0M (was 380.1M) and `mixed` 212.3M (was 204.1M).

1. **Most turns:** getting formatted `println` back to its old cost once the 64 KiB buffer had moved into a thread-local window. I tried five designs in a row: handing the memory over per call, handing it over only for bytes prints, switching back and forth between the two, and two versions of the window owning the memory. Each needed a full probe build and callgrind runs. The bytes target was met early; protecting the formatted path is what ate the budget.
2. **Looked up:** the unsafe crate rules from ADR-218 (a crate in `crates/unsafe/`, a README listing every `unsafe`, four checks including miri) and the existing `joined-borrow` crate as a model. I also looked up how output buffering is laid out in ADR-output-buffering-v1 D5, and that `nikaia build` without a `[build]` table gives an unoptimized binary.
3. **Checks:** the crate's own tests, clippy and miri (stacked and tree borrows) were useful. Callgrind on 5 probes per design was needed. Wasted: a hand-built `Fd::write` that split one write into two (slower, reverted), and a stale build profile that needed `rm -rf p/target`.
4. **Change that would have saved the most:** the brief should name the cases that must not get slower (formatted `println`, a mix of `println` and `print`) with their old figures and probe programs. I found those regressions late, after two designs were already built around bytes-only prints.
5. What the issue lacked:
   - `broke I5`: no figures to protect for the formatted path, only the bytes targets.
   - `rules-gap`: it did not say that the fast path must not cost formatted calls anything.
   - `knowledge: Core | nikaia build with no [build] table gives an unoptimized binary, so a probe's figure is meaningless without the LTO table.`
6. Traps for the next builder:
   - `Fact: Core | changing only the [build] table of a probe's nikaia.toml reuses the stale cargo profile; delete the probe's target/ first.`
   - `Fact: Lowering | nikaia-std has #![deny(unsafe_code)]: raw-pointer buffers go into a new crates/unsafe/<crate>, which needs its own README, the four checks and an ADR-218 D4 row.`
7. For the next builder in this area (Standard output performance):
   - `Fact: Standard output performance | probes are 1M × print(Bytes 64B), 100 × 64 KiB, 1M × println(f"..."), and a mixed one; measure with callgrind and NIKAIA_RUNTIME_CONFIG=blocking.toml, stdout piped.`
   - `Fact: Standard output performance | 2026-12-14 a1f077ef8: references are ref64c 18,603,645, refbig 475,254 and reftext 37,631,284 Ir; before the change fmt64 was 380,124,746 and mixed 204,061,958 Ir.`
   - `Fact: Standard output performance | 2026-12-14 run lto13 (uncommitted): bytes64 18,603,733, big 497,306, fmt64 411,041,936, mixed 212,321,930 Ir; the formatted path pays about 31 Ir per call in write_str and the window's close/open.`
