Result: partial
Files: crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_arm_reading_a_number_off_a_part_lends_it.nika tests/compiler/tests/an_arm_reading_a_number_off_a_part_lends_it.stdout
Commit: keeps: an arm that reads a number off a part it binds leaves the parameter lent
Body: `next => next.value` over a `Node?` field counted as handing on the part, since the walk knew no type for a name an arm binds. The walk now gives each such name its declared type (`keeps_bound_types`, from the ledger's structs and variants), and a copied scalar read off one is a copy. A field of such a name was also looked up among the parameter's own fields of the same name; it is now looked up in the part's type.
Part: #4600
Gate: green
Changelog: An arm that reads a number off the part it binds (`next => next.value`) lends the parameter instead of taking it.
Reviewed: 25510bf3570e7568b36a6e113b30808f5b8e8369a4c4c77f7685d88d69e895d6
Pushed: local 869c2ad873a97136250c4a454b966c4184e432c5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
