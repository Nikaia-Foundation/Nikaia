Result: done
Tests: `nikaia test --project tests/compiler` with the compiler built at HEAD (91d83e3695): `--filter publish_` 6 passed, 0 failed, and `--filter registry_check` 7 passed, 0 failed; the other 130 tests of the red check passed in the driver's own run and I did not rerun them.
Gate: green
Deviation: I installed `openssh-client` on this machine with apt-get instead of fixing a commit, because the only failure was the missing `ssh-keygen`; no file changed and nothing was committed, and I did not run `pre-push.nika`.
Found: nothing in the repository provides `ssh-keygen`, which the `publish_*` and `registry_check_*` tests call, so a fresh cloud container without it goes red: `Error: no such file or directory: ssh-keygen`
Found: `tools/registry -- publish` without `ssh-keygen` does not say what needed it: `(raised below Nikaia; no site recorded)`
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Fact: Core | The `publish_*` and `registry_check_*` tests need `ssh-keygen` (package `openssh-client`), which this cloud container did not have on 2026-12-27 at 91d83e3695; check `command -v ssh-keygen` before blaming a commit.
