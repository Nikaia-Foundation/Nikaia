1. **Most cost:** two wrong attempts before the third worked. Each cost a full `lower-std` → build → `lower-std` cycle. I first called `kept_unseen` on `still` arguments, but the local is `lasting`. Then I tried `read_through` and the `demoted` flag, but a literal local has no position word. A trace eprintln showing `lasting=true still=false` would have pointed straight to `owned_literal_lets`.
2. **Looked up:** that `std.contracts` keeps `keeps = ["value"]` for `Sender::send`/`try_send`, and that `ask.methods.keys` buckets entries by method name. I also had to learn how literal lets become owned: through `walk.flows.owned_lets`, via `owned_literal_lets`, not through a position word.
3. **Checks:** Useful: the binary freshness check, the reproduction, the fails-before run on `$NIKAIA_OLD`, the fixpoint, and the program-test filters channel, literal, send and keep. Also clippy, pre-push and the commit dry run. Wasted: the `--filter keep` run (216 tests), which was too broad for a change this narrow. The first two build cycles were also wasted, as in (1).
4. **One change:** builder.md should say: "in `text_tiers.nika`, trace the argument's kind (`still`/`lasting`/`view`) at the call site before choosing a rule". The kind decides which helper applies.
5. **Issue:**
   - `wrong I7`: the issue suspected the "Into a container" rule's `still` path. The argument is `lasting`, and the method needs `std`'s kept-argument contract, not a list of method names.
   - `knowledge: Text tiers | A literal local is made owned only by owned_literal_lets (walk.flows.owned_lets); position-word demotion never reaches it.`
6. Facts for the next builder:
   - `Fact: Text tiers | A literal local is lasting, not still: kept_unseen does nothing for it, owned_literal_lets is what makes it String.`
   - `Fact: Text tiers | Whether std keeps an argument is read from contract.keeps on the ask.methods.keys bucket; std_kept_arguments (text_tiers.nika) gives that per argument.`
7. `Fact: none`. The brief named no topic section, and I measured nothing.
