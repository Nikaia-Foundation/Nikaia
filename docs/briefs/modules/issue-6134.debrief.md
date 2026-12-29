Fact: Core | Run `scripts/warnings.nika` on a changed compiler `.nika` before the build: a new `fs::` call with `fs::Root::Anywhere` on a parameter is a new NK1308, and `fs::read_dir(".", fs::Root::Dir(dir.clone()))` avoids it (2026-12-28, 72e121ada4).
Fact: Core | Give `nikaia fmt` exact file names, never a glob: `*director*` also rewrote three test files of others (2026-12-28).
Fact: Core | The parent of a bare file name such as `row.nika` is the empty path, and `fs::canonical(".", fs::Root::Dir(""))` fails, so use `"."` for it (2026-12-28, 72e121ada4).
