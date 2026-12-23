1. **Most cost:** rebuilding the probe, because the issue's `Lines` was defined in another run. My first tries hit NK1148 (a struct is its own constructor), NK1214 (no bracket cuts on text) and NK2305 before I had a probe that reproduced the bug. That took about 6 turns. The build cycle itself was one background run plus one rebuild to check the lowering was stable.
2. **Looked up:** how to cut text (`find` → `before(m.start)` / `after(m.end)`); where the result lifetime is chosen (`emit_function.nika`, `inner_views`, line ~650); and the #948 Cursor test as a model.
3. **Checks run:** both cycles, probes a/b/d/t, the new test in both settings, the `method` and `view` groups, clippy, fmt and pre-push. Wasted: the second `lower-std` after `nikaia fmt`. It was needed only because I formatted after the build; formatting first would have saved one cycle.
4. **One change:** a builder.md rule to "`nikaia fmt` the `.nika` before the cycle's first `lower-std`, never after", which saves a whole re-lower and rebuild.
5. **What the issue lacked:**
   - `broke I5`: the probe cited "the `Lines` above" without its definition, so it was not copied whole.
   - `knowledge: Checker and views | under impl<'a>, the emitter's view-of-a-view-field rule (inner_views, #948) covered only free functions; methods now use self_views.`
6. **Traps:**
   - `Fact: Probes | Text is cut only at a Match (`r.before(m.start)`, `r.after(m.end)`); `s[a..]` is NK1214, and `find` returns a `text::Match`, not an index.`
   - `Fact: Probes | A struct's name is its constructor, so a `fn Lines(...)` beside `struct Lines` is NK1148; build it with `Lines { ... }`.`
   - `Fact: Probes | `self.f = self.f.after(..)` after a view cut from `self.f` draws NK2305; bind `let r = self.f` first in a method (the free-function form is refused either way, a Found of issue-3363).`
7. **Work area (method result lifetimes in the emitter):**
   - `Fact: Lowering and lower-std | A method's result lifetime is chosen in emit_function.nika: `self_views` (#3363, f260cac6, 2026-12-09) beside `inner_views` (#948) feeds `EmitLifetimes::Named`, which writes the impl's `'a`.`
   - `Fact: Lowering and lower-std | `nikaia lower p.nika` and a grep for `fn NAME` in p.rs shows a method's lifetime in seconds, with no lower-std.`
