Result: done
Files: docs/generated-code.md
Commit: docs/generated-code.md: the helpers the emitter writes, their counts, cost and fate
Body: Every helper the emitter writes, counted in the lowered tests/compiler and benches/ programs, the ten most frequent and every proven::* form callgrinded against the plain Rust at opt-level 0 and 3 (codegen-units=1), each marked keep, replace or decide. The list read is replaced (3b5445b1); index::set, index::or, num::value and index::as_text are replace, filed with their figures; proven::* (ADR-218 D1), index::at and count::of (ADR-285 D5) stay.
Part: #3558
Tests: docs only; step 1 (3b5445b1): a_list_read_is_rusts_own_index new and fails on the old binary, 6 touched tests/compiler tests --both-settings ok, filter index 75/75, it 8 modules 139 ok, clippy clean, lower-std fixpoint
Gate: green
Deviation: programs and std modules now allow unused_parens (the brackets of (&xs[i]) are the emitter's, a field or method after the read needs them); lowered std modules allow clippy::deref_addrof for *(&xs[i])
Found: index::set on a list costs 67 vs 51 Ir (Vec) and 74 vs 60 (List) per write at opt-level 0 against BASE[at(i)] = v, the same 10 at 3 (docs/generated-code.md, #3558); replace in emit with the list_indices fact as the read (3b5445b1), cause traced: emit writes index::set for every indexed write
Found: index::or costs 46.3 vs 36.7 Ir per call (98 vs 82 to a view) at opt-level 0 against a plain match, same at 3 (docs/generated-code.md, #3558); the emitter is not given the option's type (owned, &T copied, view), suspected: emit_core_reads.nika's `??` arm, settle by reading which fact names the left side's type
Found: num::value costs 53 vs 41 Ir at opt-level 0 against x / *x, 1.75 both at 3 (docs/generated-code.md, #3558); needs whether the value is a reference, cause traced: emit writes num::value where that is not known
Found: index::as_text costs 66 vs 58 Ir at opt-level 0, merged at 3 (docs/generated-code.md, #3558); the plain form needs the text's Rust type, cause unknown which fact could give it
Needs: none
Changelog: Faster list reads at opt-level 0: a list's read is Rust's own &xs[i] (89 -> 59 instructions); docs/generated-code.md lists every helper the emitter writes, its count and cost
Issue: fits I1-I13; the four remaining replaces each need a type fact the emitter lacks
Comment: #3558 List read replaced in 3b5445b1 (O0 89 -> 59 Ir, O3 10 -> 10); index::set (+14..16), index::or (+10..16), num::value (+12), index::as_text (+8) at opt-level 0 left as replace, filed as Found with figures; table in docs/generated-code.md
Friction: a_kept_list_map_of_a_map_runs_element_by_element failed once in a run of several filters and passed twice on its own right after, unchanged (shared cache race suspected)
Reviewed: 791ee10876d38be77aed1ffbb38230784eb274c352733f29601a9ea1533c0705
Pushed: local 8909e604c661769557125edeb204a5a6978f5cc7
Disk freed: kern/target deleted; target/nikaia-project-tests 2.1G, / 5.6G free (86%); new cache entries over 100 MB: rlib/df8bcfe6 550M, rlib/af187e66 463M, rust-library-user/b03df4e1 941M
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
