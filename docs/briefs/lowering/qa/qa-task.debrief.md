1. **Cost:** the cold debug-profile clippy run (3m23s) took the most time. The turns went on working out whether the two red steps came from the commits or from the machine.
2. **Looked up:** nothing in ADRs or the language. I had to find when `ssh-keygen` was installed (`/var/log/dpkg.log`), why clippy was killed (`dmesg`) and the cgroup memory limit.
3. **Checks:** I ran the `publish_` and `registry_check_` tests and clippy, and none was wasted. One `echo` call and one `tail` of the clippy log while it was still running were wasted.
4. **Best change:** the driver should mark a failure as a machine cause (`SIGKILL`, `no such file or directory` for a host tool) and re-run that step once before it starts a QA agent.
5. `rules-gap`: the QA input did not say when the red run happened or that clippy had been OOM-killed by the cgroup. It only showed `signal: 9`.
6. `Fact: Core | A short-check step that died with signal 9 may be the memory cgroup (check dmesg for "Memory cgroup out of memory"; limit 14.3 GB, clippy-driver 4.5 GB resident, 2026-12-26, bc33931824); re-run it before looking at commits.`
   `Fact: Core | The publish_* and registry_check_* tests in tests/compiler need ssh-keygen (openssh-client); without it 8 fail with "no such file or directory: ssh-keygen".`
7. `Fact: none`
