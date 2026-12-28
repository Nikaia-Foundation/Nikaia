Fact: Prover | Raise `WALK_VERSION` in `bounds_proven.nika` before the first `lower-std` of a walk change (`y` if it only proves more).
Fact: Prover | After a raise of `y` alone, kept walks in `~/.cache/nikaia/walks` are still taken, so compare an old and a new binary only with a fresh `XDG_CACHE_HOME`; `NIKAIA_NO_CACHE=1` alone still showed the old answer (2026-12-28, eb5da267).
Fact: Prover | A new claim shape in `bounds_derived.nika` goes last in `derived_claims` on a budget of its own, so it pushes out no claim asked before it (2026-12-28, eb5da267).
