Result: partial
Files: none (3 local commits: 2955466dd emitter write_fmt, dae91bdbb logic Fourier-Motzkin on rank forms, 13e0ea10b pre-sized key texts)
Commit: 2955466dd dae91bdbb 13e0ea10b
Body: Allocator Ir of `nikaia check b.nika` (callgrind, malloc+free+realloc inclusive): 1,009.4M -> 911.9M (push_str(f"…") lowers to write_fmt into the text) -> 692.8M (lg_contradictory_at/lg_eliminate on rank forms with checked merges, atoms by view not cloned, names moved via BTreeSet::drain, vectors pre-sized, lg_add/lg_add_constant take their operand by value, arena.nodes[id] views not at() clones, lg_copy/variables clone only new names) -> 677.6M (lg_written, LgNormal::text, proofs_written pre-sized); total Ir 2,764M -> 2,190M; output identical to baseline (cmp), logic package 48/48.
Fixes:
Part: #2382
Pushed: local 13e0ea10b
Tests: push_str_of_formatted_text_formats_into_the_text --both-settings green (passes on old binary too: an optimisation); nikaia test --project packages/logic 48 passed; check output byte-identical to baseline; clippy clean; pre-push green for each commit
Gate: green
Deviation: Allocator Ir is down 33 % (1,009M -> 678M), not halved; below the top 16 sites the tail is flat (no site over 1.3 %), so the rest needs many small changes or an allocator decision.
Found: `use std::hash` then `fn main() throws { let mut v: Vec[String] = ["b", "a", "b"]; v.sort(); let r = v.binary_search("b"); println(f"{v.len()}"); match r { i => println(f"{i}"), null => println("no") } }` passes the checker and then rustc refuses it ("mismatched types, expected `&&_` found `&'static _`", exit 101, "This is a bug in Nikaia"); it should print 3 and 1. Suspected cause: the emitter passes the literal key as `&str`, not `&String`, in the binary_search argument (emit_core_args/emit_core_calls, unchecked).
Needs:
Changelog: The prover and its integer solver allocate a third less: Fourier-Motzkin elimination works on rank forms and borrows its atoms, key texts start with room, and `s.push_str(f"…")` formats into `s`; allocator Ir of a check 1,009M -> 678M, total Ir 2,764M -> 2,190M.
Issue: #2382 meets I1-I13 except that "allocator Ir at most half" in Done when did not say whether a different allocator (a Rust dependency, a decision) is allowed; site-by-site changes reach about a third.
Owner:
Comment: #2382 Left after 3 commits (allocator Ir 678M of 1,009M): lg_contradictory_at 100M (per call it clones each name into a BTreeSet and then into ranks; one clone needs BTreeMap values_mut, refused NK1307, or a sorted Vec with binary_search, whose is_sorted proof is lost after dedup and across a call), proofs_ask 63M (`hash::sha256_hex(normal.text().bytes().collect())` lowers to a Vec<u8> copy of the text; an emitter rule `&x.bytes().collect::<Vec<_>>()` -> `x.as_bytes()` for a `&[u8]` parameter would remove it), LgIndexed::items 20M, lg_normal_of 20M, lg_written 15M, TermArena::var 12M (clones the name; a by-value `var` would save the clone in lg_copy), lg_indexed 12M, lg_formula 11M, bounding_in_elements 11M.
Friction: Changing `LgIndexed::items` to take `formula: LgFormula` by value drew NK1102 at `for part in parts { out.extend(self.items(part)) }` with parts an owned `Vec[LgFormula]` (the loop yields views); a consuming loop over an owned Vec to move elements out was not found, so the change was reverted.
Disk freed: target/nikaia-project-tests 2.1G (limit 2G), / 6.6G free of 252G (84 %); no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-20: accepted as partial; the binary_search defect is filed as #2389 (bug lane), the allocator question as #2390 (owner decision, with #2383); #2385 takes the per-site warnings.
