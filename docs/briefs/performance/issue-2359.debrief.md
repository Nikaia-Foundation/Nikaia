1. **Most time:** the two real `game.nika -- json-small` runs (about 5 minutes for the first, mostly cargo and nikaia builds; the second was quicker on warm builds). Reproducing the json-large callgrind run took 8 s and settled the question at once.
2. **Looked up:** how `count` and `must` in `benches/game/game.nika` are wired (stderr goes to a shared log that the failure message never prints). The brief could have pointed at `count`, around line 408. I had to find out myself that `brk segment overflow` is only a valgrind warning.
3. **Checks run:** a direct callgrind rerun, `nikaia check`, `fmt --check`, the real json-small run twice, the fake-valgrind failure run, pre-push. None was wasted. The second real run checked the per-binary naming that I changed after the first run showed the Rust on/off binaries sharing the name `json`.
4. **One change:** a friction issue about a bench script should name the script's function and say "rerun the failing step directly first". That separates an environment flake from a script defect in one call.
5. **What the issue lacked:**
   - `broke I7`: the friction implies brk overflow is the cause, without marking it suspected; a successful rerun shows it is a harmless warning.
   - `rules-gap`: a friction line about a tool's output should carry the command to rerun the failing step alone (here, the valgrind line with its env and stdin).
   - `knowledge: Measuring | game.nika's target/game-bench/out is shared by every run, so two concurrent game.nika runs overwrite each other's callgrind output.`
6. **Facts:**
   - `Fact: Measuring | valgrind's "brk segment overflow ... can't grow" line is a warning that every successful callgrind run of a Nikaia or Rust binary prints, never the cause of a failure.`
   - `Fact: Measuring | benches/game/game.nika writes into one target/game-bench, so never run two game.nika at once; a failing step reruns alone with NIKAIA_RUNTIME_CONFIG=target/game-bench/<game>/runtime.toml valgrind ... < target/game-bench/out/<game>.input.`
