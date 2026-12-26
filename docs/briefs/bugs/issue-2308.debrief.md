1. Almost nothing cost turns. I read the brief, saw #3309 listed as open under the issue states, ran one git check and wrote the report.
2. Nothing. The prompt already held the dependency's state and the supervisor's "Needs #3309".
3. I ran `git log -400 --grep='Fixes #3309'`, which was redundant once the prompt listed #3309 as open, and the disk check, which is required. I didn't run the issue's probe: a dependency still open ends the run before the probe, as the rules say.
4. Don't dispatch the brief at all while a `Needs #N` in a comment is still open. The driver could read the comments as well as the `Needs:` fields of reports.
5. The issue was `complete` for a builder. The comment names its dependency plainly. One point on dispatch: `rules-gap: an issue whose comment says "Needs #N" with #N open was queued as ready (label decision → ready alongside an open Needs)`.
6. Fact: Core | A supervisor comment that relabels an issue `ready` can still carry `Needs #N`; check that comment's `#N` against the state list before anything else.
7. Fact: none. I did no work in the Ledger and bounds proofs area, so I measured nothing.
