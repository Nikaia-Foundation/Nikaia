Result: partial
Files: none
Commit: none
Body: Reproduced on develop f846e4420 with an uncached lower-std (NIKAIA_LOWER_CACHE_SALT fresh, --sysroot of a git archive copy): with the issue's form of the Expr::Variable arm in check_core_places.nika (~1325), lowered check_core_index_of's `Ty::Named { name: item, args: inner, .. }` arm loses `ref` (`name: ref item` becomes `name: item`); with HEAD's form (`let kept = state.facts.pos_texts[local.id] ?? return null; return kept.clone()`) it keeps it. Narrowed: only the `.get(local.id)?.clone()` part triggers it (variant with just the `: CheckLocal` annotation keeps ref; `let kept = ...get(local.id) ?? return null; return kept.clone()` keeps ref; `return state.facts.pos_texts.get(local.id)?.clone()` drops it, each with the same 1-node shift). Ruled out: a node-id shift alone (HEAD's file plus a 1-node dummy fn keeps ref; the issue's form plus a 3, 4 or 5-node dummy fn stays bare); package-level id-keyed facts (PackageFacts/CheckPackage hold none); cross-file walks (instantiations_beside, unroll and field_copies walk only this file). Not fixed, nothing committed.
Fixes:
Pushed: none
Tests: uncached lower-std of copies only (HEAD form: ref; issue form: bare; K-node shift copies as above); no test added, since no fix was made
Gate: green
Deviation: no fix and no test: no cause found within the 40-turn time box
Found: lower-std drops `ref` in lowered check_core_index_of's `Ty::Named { name: item, args: inner, .. }` arm (match subject `args[0]`, lowered as `*unsafe { nikaia_std::proven::read(&args, 0) }`) when check_core_places.nika's Expr::Variable arm (~1325) reads `let local: CheckLocal = state.binding(world.words.resolve(name)) ?? return null; return state.facts.pos_texts.get(local.id)?.clone()` instead of `let kept = state.facts.pos_texts[local.id] ?? return null; return kept.clone()`; it should keep `name: ref item`, as the HEAD form does, and rustc otherwise gives E0308; probe: replace the arm in a git archive copy, run `NIKAIA_LOWER_CACHE_SALT=x target/fast/nikaia lower-std --sysroot COPY/crates`, grep `Named { name:` in lowered/check_core_places.rs; suspected: check_core_flow.nika check_core_flow_lent_parts / check_compare.nika parts_lent (lent_bindings keyed by id_of(arm.body), so per-file ids collide) or a per-file fact the SafeMethod `?.clone()` on a `Vec::get` result sets (std_gets/copied_walks keyed by id_of(expr)), since only that shape flips it (`.get() ?? return null` then `.clone()` keeps ref); cause unknown
Needs:
Changelog:
Issue: fits I1-I13; its probe reproduces
Owner:
Comment: #2454 Reproduced on f846e4420 with an uncached lower-std of an archive copy; a node-id shift of 1, 3, 4 or 5 nodes does not flip it, so it is not a plain id collision from the arm's size; only `return state.facts.pos_texts.get(local.id)?.clone()` flips it (the annotation alone and `.get() ?? return null` then `.clone()` keep ref); suspects are lent_bindings via parts_lent and the facts the SafeMethod `?.clone()` sets
Friction: each uncached lower-std of a copy takes several minutes, and a traced compiler build was not possible (8.6G free, a second target/ is forbidden), so bisecting the checker fact cost most of the turns
Disk freed: none; target/nikaia-project-tests 2.9G, / 8.6G free of 252G, no new cache entry over 100 MB, scratch dir 110M
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-23: accepted partial; the Found is filed as #2781 (queued); #2454 stays open until it is fixed.
