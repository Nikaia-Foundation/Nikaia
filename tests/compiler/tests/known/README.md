# Known defects

A test program here pins a defect that is not fixed yet: `NAME.nika` and,
beside it, the output it should give once the defect is fixed
(`NAME.stdout`, `NAME.stderr`, as in `tests/`). Its first line names the
issue:

    // Known defect: TITLE (#N)

`nikaia test` never runs them, so they fail no run and no CI. After a fix,

    cd tests/compiler && nikaia test --known

runs them (`--details` shows why each that fails fails, in full); each that passes moves into `tests/` and is a test like every
other from then on. The report says which issues no known defect names any
more: the commit that moves their tests may say `Fixes #N`, else `Part of #N`.
Write a path in an expected message as `tests/NAME.nika`, where the test
will live once it moves.
