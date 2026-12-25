1. **Biggest cost:** working out why `ws.first()`, `ws.get(0)` and `enumerate()` still reach rustc. I traced it to `view_of_type` turning a Seq into Unknown. I also lost a few cycles on wording, where the NK2702 summary line counted my refusals as "walked a second time" until I added a counter of its own. A drain test with two different lambdas also failed in rustc on a separate closure-type defect.
2. **Looked up:** the text of ADR-105 D2/D4 and ADR-094 D4; where the `for` binding sets `lent` (`CheckLocal.lent`); `a_sequence_is_taken` in check_takes.nika; `spoken` in ty.nika; and the fact that `ty_shown` drops `Shape.timed`. The brief could have named `spoken`, `ty_shown` and check_takes.nika directly.
3. **Checks run:** fails-before on the old binary (useful), the 3 new tests, the 33 touched tests (useful: they caught par_iter_to_a_function.stderr), lower-std fixpoint, pre-push, and a grep of the `it` tests (cheap, found nothing). None was really wasted, except one rebuild for a wording change.
4. **One change:** the brief should state the root cause per item: for NK1245, "`timed` is not printed by `ty_shown`, so the two arms dedupe to one". For item 1, the place that marks a lent element.
5. **What the issue lacked:**
   - `broke I7`: no cause given, traced or suspected, for either item.
   - `decision`: refuse or emit was left open. The brief allowed either, so it cost no turns, but it should have been settled.
   - `knowledge: Lowering | a Seq has no view type (view_of_type gives Unknown), so a borrow of a sequence through first/get/iter is never tracked as lent.`
6. **Facts for the next builder:**
   - `Fact: Core | ty_shown omits Shape.timed, so two Par types that differ only by within: print the same; use spoken() where the difference matters.`
   - `Fact: Core | a list literal of two closures-built walks (different lambdas) reaches rustc as NK1343 "no two closures have the same type"; tests with a list of walks must use one element or one lambda.`
