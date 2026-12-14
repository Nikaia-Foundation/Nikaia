1. Almost nothing. The prompt listed #3706 as open, so the run was blocked from the start. I read the brief, then ran one `git log --grep` and one message check, because a commit naming #3706 (9322f478c) only says `Part of #3706`.
2. Nothing. The prompt's dependency state settled the question by itself.
3. I ran `git log -400 --grep='#3706'` and read that commit's message. Neither was wasted: they confirmed nothing had landed a `Fixes #3706`. I ran no build, probe or test.
4. Have the driver skip an issue whose newest comment adds `Needs #N` for an open issue. This issue was queued while #3706 was still open, so the run had nothing to do.
5. `broke I4`: the issue body still lists only the old Needs lines (#3338, #3321). The live ones (#3705, #3706) appear only in a comment from 2026-12-13, so the driver read a stale body and queued the issue. The body should carry the current Needs lines.
6. Fact: Core | A commit that says only `Part of #N` does not close #N, so a dependency it names stays open until a commit with `Fixes #N` lands.
7. Fact: none (I took no measurements in this run).
