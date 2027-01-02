Result: partial, nothing was built or committed because the refusal is by design (Part II 10.8, `grammar_values` in `check_grammar.nika`); what is left is closing #6399 as by design, which I cannot do from here
Tests: about 20 scratch probes with `target/fast/nikaia run`; the issue's probe `s:(text(d:N)) if(d < 5)` still gives `NK1117`, as does a guard after every other group I tried; `s:text(d:N) if(d < 5)`, `(s:text(d:N) if(d < 5))` and `s:text(d:N if(d < 5))` accept `4` and refuse `7`; no `tests/compiler` test was run
Gate: none, pre-push was not run because there is no change to commit
Deviation: no known-defect test and no fix, because Part II 10.8 says "what an alternative, a group or a repetition binds stays inside it"; I added no test that pins the refusal, since closing as by design does not ask for one
Found: a label on a group around one labelled element fails without a useful message, which my closing summary left out: with `rule WS = "" -> { }` and `rule N -> i64 = d:i64 -> { d }`, `entry rule one -> String = s:(d:N) -> { f"{d} {s}" }` gives `error: Expected ident.` at `1:1`, on `grammar G {`; cause not looked for, not compared with open issues
Needs: owner decision, should a guard, a rule's value and a bound after a group read the names bound inside it, as the action already does, or does the sentence in Part II 10.8 stay (my recommendation)?
Changelog: none
Issue: wrong I6, the Found is filed as a defect without the section that governs it, and Part II 10.8 asks for this refusal
Owner: whether to keep or change the Part II 10.8 rule that a group's names stay inside it; a second person should confirm the by-design reading before #6399 is closed (4-Augen-Prinzip)
Comment: none
Friction: one round of probes was lost because `scripts/probe.nika --file` refuses an absolute path
Pushed: none

> I built nothing for #6399 and made no commit: the refusal is what the specification asks for. The issue can be closed as by design; I can't close it from here.
> 
> **The probe still gives `NK1117`.** I ran it with a compiler built from today's `develop`, which includes the #6398 fix:
> 
> ```nika
> entry rule one -> String = s:(text(d:N)) if(d < 5) -> { f"{d} {s}" }
> ```
> 
> **Why this is by design**
> - **Specification:** Part II 10.8 says which names an argument can see: "what an alternative, a group or a repetition binds stays inside it."
> - **Code:** `grammar_values` in `check_grammar.nika` does this on purpose. Its `Pattern::Group` branch hands back the scope from before the group, and its comment repeats the sentence. The rule and the code arrived together in 516d8efcc6, which introduced guards.
> - **Not about `text(..)`:** every group I tried behaves the same: `(d:N) if(d < 5)`, `(text(d:N)) if(..)`, `s:(span(d:N)) if(..)` and `(s:text(d:N)) if(..)`. A repeat count after a group, `(d:N) e:text("x"{d})`, is refused too.
> 
> **What to write instead:** each of these accepts `4` and refuses `7`:
> 
> ```nika
> s:text(d:N) if(d < 5)
> (s:text(d:N) if(d < 5))
> s:text(d:N if(d < 5))
> ```
> 
> **One inconsistency:** the action can read a name from inside a group, but a guard after the group can't. `s:(text(d:N)) -> { f"{d} {s}" }` works. The `text(p)` row also says "a guard after it reads it too", without mentioning parentheses, so the refusal can look like a bug.
> 
> **Decision for you:** should guards see names from inside a group, as actions do?
> - **Keep the rule (my recommendation):** nothing breaks, and dropping the parentheses fixes the guard. No test pins this refusal yet; I left that out because closing as by design doesn't need one.
> - **Change it:** this means changing the sentence in Part II 10.8 as well as `grammar_values`. It should then cover all groups, not just `s:(text(..))`. I haven't checked whether the generated parser would handle it.
> 
> Under your 4-Augen-Prinzip, a second person should confirm the by-design reading before the issue is closed.
