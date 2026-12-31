# Working without a driver

For a session told to work without a driver. It does by hand what a lane's
driver does, in the driver's order. The driver is the description: read
`scripts/drive.nika`, its head comment first, then the function named at
each step below. Nothing of it is repeated here.

1. **Take the newest `develop`** before each piece of work, as the driver
   does before each issue.
2. **The work order is the issue.** It gets `wip` when the work starts and
   the label its result asks for when it ends (`drive_wip_start`,
   `drive_wip_after`).
3. **The short checks before a push**, on the work merged with `develop`:
   `nikaia run scripts/drive.nika -- --merge-check BASE`
   (`drive_merge_check`). Red is repaired before anything is pushed.
4. **Push HEAD to `queue/<name>`** and nothing else (`drive_queue_push`).
5. **The mark is not set by hand.** `checked/<name>` comes from the
   collector's `--check-branch` (`drive_check_branch`).
6. **The release is the integrator's**: no version line, no
   `CHANGELOG.md`, no badges.
