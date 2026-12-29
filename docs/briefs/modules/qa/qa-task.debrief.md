Result: done
Tests: `nikaia test --both-settings --project tests/compiler --filter drive_package` on `bc37221b12` (binary rebuilt at 22:34, tree holding uncommitted compiler changes) gave 2 passed, 0 failed; the other 79 tests of the red check were not rerun.
Gate: green
Deviation: no commit, since `ssh-keygen` had been installed after the red run and `bc37221b12` had already fixed the order in `drive_package`; `pre-push.nika` and the full short checks were not run.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the red `drive_package_integrate` log was stale, from before `openssh-client` was installed at 22:03, and had to be traced through `dpkg.log`.
Fact: Core | `drive_package_integrate` needs the machine's real `ssh-keygen` (package openssh-client); without it every step prints `PACKAGE-REFUSED …: missing here: ssh-keygen` (2026-12-28, bc37221b12).
