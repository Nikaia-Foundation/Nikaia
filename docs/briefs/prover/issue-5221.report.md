Result: done
Tests: two new programs and the existing pair, twin-list and rule tests at both settings: 103 passed; filters lambda and kept_: 405 passed; scripts/unproved.nika: compiler index 822 to 809, overflow 885, division 3
Gate: green
Deviation: two fields of one value (`row.cols`, `row.ks`) are not asked of the callers but left to the type's rules, as `self` fields are: asked, they had five files of packages/logic proved twice and the work gate red
Found: none
Needs: none
Supervisor: 2026-12-28: accepted; the builder ran into the 150 minute limit, the supervisor finished, measured and committed its work
Changelog: An index into one list parameter bounded by the length of another, such as `flags[k]` below `items.len()`, needs no bounds check when every caller in the package proves the lengths related.
Owner: none
Pushed: local a7394cd7ca69bba8f39e9b9516c5ca321d212a20
Commit: A list indexed below another's length asks its callers for both (Fixes #5221)
