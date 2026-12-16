Result: blocked
Gate: green
Pushed: none
Tests: none run for this issue (nothing built); the issue's probe reproduced on a binary built from 45cc324e7: `let c = io::lines()` then `println(f"{c.min() ?? "none"}")`, stdin `b\na\n`, NK1343 mismatched types (emit_kept_walk writes the owned walk, `Option<Text>`, and the `??` beside a view writes `index::or(.., || "none")`, for which no `Or` fits)
Deviation: none
Found: An optional held line (a `String?` kept across turns of a stream loop, ADR-stream-buffers-v1 D2's second row) is refused by rustc, the mechanism #3998's decision builds on: `use std::io` / `fn main() throws { let mut prev: String? = null; for l in io::lines() { prev = l }; if prev != null { println("some") } }` with stdin `b\na\n` draws today, on a binary built from 45cc324e7, NK1343 "mismatched types, expected struct `Held<Shared[Keep]>`, found enum `Option<_>`" (the `let` is typed `Held`, its `null` is `None`, `prev = l` writes `Some(.. .hold(..))`), and the same with `println(f"{prev ?? "none"}")` after the loop; it should print `some` (and `a`): D2 counts a fixed number of names, a `String?` is one, and NK1343 says the checker accepted it. Traced: emit_stmt.nika's streamed `let` (`stream_held_type` as the annotation, no `Option<..>` for a `String?`) and emit_core_flow.nika's `??`, which hands an `Option<Held<K>>` by value to `nikaia_std::index::or`, for which nikaia-std has no `Or` (only `Option<&Held<Arc<Keep>>>`). How `??` reads an optional held view (a new `Or` impl in nikaia-std, which is hand-written Rust, or the emitter opening it itself: `match &x { Some(h) => &**h, None => .. }` for a name, `x.unwrap_or_else(|| Held::literal(..))` for a call's value) is no decision yet
Needs: supervisor decision
Changelog: none
Issue: fits I1-I13, but its *To build* 1 rests on a form that does not exist yet: the `prev = ev` mechanism holds a `String` (a_line_kept_as_the_previous_one_is_counted), never a `String?`, and `min`, `max` and `find` hand back a `String?`; the candidate's count also needs buffers.nika's plan to count a kept walk, which today counts only the names of a `for` over a stream (`StreamLoop.counted`)
Friction: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
