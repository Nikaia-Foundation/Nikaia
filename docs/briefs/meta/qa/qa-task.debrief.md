1. **Time:** the `lower-std` / build / `lower-std` / unproved cycle and the pre-push run, about 7 minutes together. No search cost many turns.
2. **Lookups:** which of the unproved sites were new (I used `git blame` over about 30 refusals), and that the std-cache failure was already fixed on unlanded queue branches (found through `git log --all --grep`).
3. **Checks:** I ran the build and lowering cycle, `unproved --check`, the `it` test, 120 filtered compiler tests, fmt, clippy and pre-push. The first `cargo build` was wasted, and so was the clippy run whose output `head` cut off, which I had to repeat. The `sleep 1; echo waiting` call was also useless.
4. **Brief change:** have `qa-input.txt` list, for each grown unproved file, the refusal lines whose `git blame` falls in an unpushed commit.
5. **Missing from the input:**
   - `rules-gap`: it did not say the failing test had known fixes on `queue/bugs-3` and `queue/http`.
   - `knowledge: Core | A red test may already be fixed on an unlanded queue branch; check git log --all --grep=NAME before fixing it.`
6. Traps:
   - `Fact: Core | project::a_second_project_links_the_std_the_first_one_built can fail under a 2 GiB NIKAIA_CACHE_LIMIT because other tests prune the first build's std entry (fix d41903ee01, 2026-12-23).`
   - `Fact: Core | nikaia fmt on check_core_args.nika also rewrites an older broken if/else block (#4100), so restore the file and keep only your own hunks.`
   - `Fact: Core | unproved.nika --check names only the grown files; git blame the refused lines from nikaia check --unproved-checks=error to find the new site.`
7. Fact: none
