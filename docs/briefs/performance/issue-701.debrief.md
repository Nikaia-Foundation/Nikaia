1. **Most cost:** checking that each item was already built: memchr in `byteset.rs` (not `bytes.rs:104`, where the issue points), the inlines, `from_owner`. It took about 7 tool calls, which is cheap. Deciding whether this was `done` or `partial` (the owner's #718 comment against `Fixes #701`) took more thought than the code did.
2. **Looked up:** where `find` lives now (`Needle::first_in` in `byteset.rs`), whether #718 is closed, and whether a test of every offset already exists. The brief could have given #718's state, since the prompt gives the state of every issue it names.
3. **Checks:** grep and sed of the three sites (needed), one `nikaia test --filter` of the bytes test (useful proof), the binary-freshness check and the disk figures. None were wasted. I skipped `brc.sh` and builds on purpose, since nothing changed.
4. **Change that would save most:** the driver should run a "built already?" check before it queues an issue, i.e. grep for the code each *To build* item names (here `memchr` in `nikaia-std/src`), and put #718's state in the prompt when an issue's comment says another issue absorbs part of it.
5. **What the issue lacked:**
   - `broke I13`: the commits that built items 1 and 2 never marked them done on the issue.
   - `wrong I7`: the paths `bytes.rs:104` and `bytes.rs:143-147` are stale. `find` moved to `Needle::first_in` in `byteset.rs`.
   - `rules-gap`: no rule says what *Done when* means when a comment hands an item to another issue (`partial` + `Needs:`, or `Fixes`).
6. `Fact: Core | An issue older than about 300 versions may already be built under other commit subjects: grep for the code each *To build* item names before planning, since git log --grep='#N' finds nothing when its commits never named it.`
   `Fact: Core | An item an owner comment hands to another issue ("absorbed by #M") makes the run partial with Needs: #M while #M is open, and the commit that finishes #M closes both.`
