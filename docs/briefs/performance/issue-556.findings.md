# #556 findings: a workshop for a check given none

Counted with callgrind (`--trace-children=yes`, `io-method = "blocking"`),
`target/fast/nikaia` at 8991134c, `nikaia check` of a loose file, cache in
`NIKAIA_CACHE_DIR=/dev/shm/nk556`, summed over every process:

    fn square(n: i64) -> i64 { return n * n }
    comptime SIDE: i64 = square(12)        // literal.nika: = 144
    fn main() throws { println(f"{SIDE}") }

| case | instructions |
| :--- | ---: |
| no build-time call (literal.nika), the scale of a D19 refusal | 162 M |
| call, cache hit (ADR-321 D4) | 435 M (418 M compiler, of it 256 M `comptime_computed` making the program before the key; 17 M two `rustc -V`) |
| call, workshop fresh, bundle built | 747 M (+ rustc 205 M, link 55 M, `--print` 11 M, the run 40 M) |
| call, nothing cached (bundle and deps built by Cargo) | not counted: 75 rlibs and a 27 MB dylib by Cargo; once per machine, shared with every CLI build |

1. Where: the user cache already holds everything but the per-program
   `comptime/<key>/{main.rs,run,answer}`: the bundle is per machine
   (`comptime_bundle_bundle`, under `user_cache_dir()`), its deps in
   `build_time_tree()`'s rlib tree. Loose-file builds already use
   `user_cache_dir()/build-time` as their workshop (`specbook::workshop`,
   `project.rs` ~641). `user_cache_dir` falls back to `temp_dir()`; macOS and
   Windows have no tmpfs by default, so "in memory" is only Linux `/dev/shm`,
   reachable already with `NIKAIA_CACHE_DIR`.
2. Cost: above.
3. tmpfs size: 369 MB after a cold check (rlib tree; bundle dylib 27 MB),
   72 KB of workshop proper.
4. Sharing: 6 parallel `nikaia run` on one fresh workshop, 3 parallel fully
   cold `check`s on one empty cache: all right, no `.partial` left
   (`unique_beside` + rename, Cargo's lock). Cleanup: `use_entry` marks, the
   cache's `prune` evicts under `NIKAIA_CACHE_LIMIT`.

Recommendation (decision round, amends ADR-321 D19): implicit workshop.
`Reads::default()` (assets.rs, what `check::check` and the 52 test files reach)
gets `Workshop::at(specbook::workshop())` instead of `Workshop::none()`; D19's
refusal stays for when that place cannot be written or the bundle does not
build. One line of Rust plus the D19 text; the pinned test
`a_check_with_no_workshop_refuses_a_comptime_that_calls`
(it/comptime_compiled.rs) then needs an explicit `Workshop::none()`.
Risk: a library check on a fresh machine spends one Cargo build of the bundle.
