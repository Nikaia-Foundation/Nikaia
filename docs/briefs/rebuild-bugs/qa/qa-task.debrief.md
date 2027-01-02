Result: done
Tests: `nikaia test --project tests/compiler --filter drive_integrator` and `--filter drive_package_integrate` each 1 passed, 0 failed; both were red in the driver's short checks of 8e00691f; `cargo fmt --all` run; pre-push showed no red step in the lines read; full suite not run
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Fact: Scripts | A drive test that runs the package command must stub `ssh-keygen` in its `work/bin`, or it is red on a machine without openssh-client with `PACKAGE-REFUSED ...: missing here` (2027-01-02, dee85636e8).
