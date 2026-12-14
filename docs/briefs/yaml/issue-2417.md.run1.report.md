Result: blocked
Files: none
Commit: none
Body: Measured events.off (checks off, HEAD e8872d32, callgrind): deep 121,469,613, large 4,395,210,241, scalars 209,873,823 instructions. malloc+free inclusive: deep 15.6 %, large 17.1 %, scalars 15.0 %; memcpy 5.2 / 4.6 / 3.0 %. The scalar strings are the event's: on large `walk` calls malloc for 4.87 % and `fold` (text() of a plain or single scalar, a new String) for 2.85 %; `walk` is 16.5 % inclusive on large, 9.6 % on deep, 10.1 % on scalars. On deep, malloc comes from the tree's one-element lists (`task_block::List<Node>::from_iter_in`, 3.5 %) and `Place::deallocate` (6.7 %), not from scalars. The tree already holds views: the lowered `Node` has `raw: &'a2 str` and `anchor: Option<&'a str>`, and `Scalar.value` is an `EitherText`. Only `Event` owns (`value: String`, `text`, `anchor`, `tag`). Nothing was built.
Fixes: none
Pushed: none
Tests: none run; nothing committed. Probes on target/fast/nikaia (built from HEAD's sources) below and in Found
Gate: green
Deviation: none
Found: A function that pushes, onto a `mut` list parameter, a struct holding a view of another lent parameter gets that parameter inferred as `keep` (NK1102), and no form says "out's elements view n" (ADR-views-v4 D8 and D14 give `from` to results only), so yaml's `walk(n, ds, mut out)` cannot put views of the input into its events; probe `struct N {\n\traw: String,\n}\nstruct E {\n\tv: String,\n}\nfn walk(n: N, mut out: Vec[E]) {\n\tout.push(E { v: n.raw })\n}\nfn events(ns: Vec[N]) -> Vec[E] {\n\tlet mut out: Vec[E] = []\n\tfor n in ns {\n\t\twalk(n, out)\n\t}\n\treturn out\n}\nfn make() -> String {\n\tlet mut g = String()\n\tg.push_str("abc def")\n\treturn g\n}\nfn main() throws {\n\tlet input = make()\n\tlet parts: Vec[String] = input.split(" ").collect()\n\tlet ns = [N { raw: parts[0] }, N { raw: parts[1] }]\n\tfor e in events(ns) {\n\t\tprintln(e.v)\n\t}\n}` gives `error[NK1102]: walk expects n to be an N of its own ... It's declared as walk(keep n: N, mut out: Vec[E])`. The same push written inline in `events` prints `abc`/`def`. Returning a list per node instead (D16) is the per-level copy #1548 removed. In the package, `value: n.raw` in `walk` draws NK1106 *Event.value holds a String of its own*, with or without the `@stream` entry. no decision yet
Found: `Event` is the item type of both `yaml::events(docs)` and the `@stream` entry `Yaml::events`, and ADR-grammar-typed-read-v1 D7 says a `@stream` item does not borrow from the input ("yaml's Event owns its text"). So even with the first gap closed, a view-holding `Event` needs either a second, owned event type for the stream (a public API change) or a change to D7; the issue's "Where the language allows neither, stop" did not cover "the function may, the stream may not". no decision yet
Needs: none
Changelog: none
Issue: wrong I7: "Today" says the Node tree holds its own String per scalar and the bench README says "a String per scalar in the tree and again in its event", but the lowered Node holds `&str` views; on deep, malloc comes from the tree's one-element lists, not from scalars; only Event's strings and fold()'s result allocate per scalar; broke I5: To build asked "can a pub struct returned from a package hold a view" without naming that Event is also the @stream item type, which ADR-grammar-typed-read-v1 D7 makes owned
Owner: none
Comment: #2417 Measured at e8872d32 (events.off, checks off): deep 121.5 M, large 4,395.2 M, scalars 209.9 M instructions; malloc+free 15.6 / 17.1 / 15.0 %. The tree already views the input (Node.raw is &str); per scalar only Event's value/text/anchor/tag strings and fold()'s result allocate (walk's malloc 4.87 %, fold's 2.85 % of large). Blocked on two decisions: a `mut` out-list cannot receive views of another parameter (NK1102 infers keep), and @stream items must own (ADR-grammar-typed-read-v1 D7) while Event is shared by events() and Yaml::events.
Friction: none
Disk freed: scratch bench build target deleted (about 1 GB); target/nikaia-project-tests 3.7G, / 12G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Needs: none
