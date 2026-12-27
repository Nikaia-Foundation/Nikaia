1. **Most cost:** the cold callgrind runs. Two runs of about 40 minutes each were lost: the first was warm (the answer cache and `~/.cache/nikaia/walks`), and the second hung silently in `io_cqring_wait`. After that, a try at reading the env var once, as a flag field, drew NK1302 at 4 index sites and cost a full `lower-std` cycle before I reverted it.
2. **Looked up:** how to make a run cold (`NIKAIA_NO_CACHE=1` plus a fresh `XDG_CACHE_HOME`), that callgrind needs `NIKAIA_RUNTIME_CONFIG` with `io-method = "blocking"`, that the pre-push walk-version check wants a `WALK_VERSION` raise, and how the logic package's ledgers are refreshed (the copy build `ledgers.nika` does).
3. **Checks:** clippy, `cargo fmt`, pre-push, the `lower-std` fixpoint, the `sv_ask` test, and outputs compared old vs new with counters on and off (all useful). Wasted: the warm callgrind and the hung one; the `nikaia fmt` pass, which rewrote lines that were not mine and had to be undone.
4. **One change:** a builder.md line "callgrind of `nikaia`: blocking io config, `NIKAIA_NO_CACHE=1`, fresh `XDG_CACHE_HOME`", or a `scripts/measure.nika` that sets all three.
5. **What the issue lacked:**
   - `broke I9`: "count on the binary of the day" plus a GitHub comment; the comment went in as `Comment: #4012`.
   - `knowledge: Ledger and bounds proofs | A cold check --bounds needs NIKAIA_NO_CACHE=1 and a fresh XDG_CACHE_HOME, else cached walks cut 319,604 walk questions to 156.`
   - `knowledge: Ledger and bounds proofs | A change to bounds_walk.nika needs a WALK_VERSION raise (pre-push walk-version); a minor raise keeps kept walks valid.`
   - `rules-gap`: no rule asks an issue that adds counters to give the overhead the counters may cost when switched off.
6. **Traps:**
   - Fact: Core | Under valgrind `nikaia` hangs in io_cqring_wait unless NIKAIA_RUNTIME_CONFIG names a file with `io-method = "blocking"`.
   - Fact: Core | `nikaia fmt` on bounds_walk.nika and sv_ask.nika rewrites lines that are not yours; fmt a scratch copy and carry over only your hunks.
   - Fact: Lowering | A bool taken from `env::var` and stored in BoundsWalk/ProofsThread made lower-std refuse 4 index sites with NK1302; a small probe did not reproduce it.
7. **Next builder in Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | Layer counters: `NIKAIA_BOUNDS_COUNT=1` prints `nikaia-count WHAT` lines to stderr (sv_ask.nika `sv_count`, bounds_walk.nika `bounding_asked`, proofs_answers.nika); sum them with `sort | uniq -c`; 877622ffd, 2026-12-18.
   - Fact: Ledger and bounds proofs | Cold `check --bounds src/sv_simplex.nika` on a copy of packages/logic: 203.48 G Ir at HEAD before 877622ffd; found walk 91 G, normal form and key 21 G, nearest facts 15 G, shape key 10 G, solver 0.27 %; 2026-12-18.
   - Fact: Ledger and bounds proofs | Of 515 searched questions on sv_simplex, FM decided 72; the other 443 reached the engine and all stayed unknown (no fast path decided any); `scripts/gate.nika` is 996.7 M Ir; 877622ffd, 2026-12-18.
   - Fact: Ledger and bounds proofs | The counters cost 0.54 % Ir on packages/logic and 0.58 % on gate.nika when NIKAIA_BOUNDS_COUNT is unset; 877622ffd, 2026-12-18.
