Fact: Core | `nikaia lower FILE` writes `FILE.rs` and a ledger beside the source and prints only a message, so to compare two compilers use `-o` into a scratch directory and diff the files (2027-01-02, 86cb2a7906)
Fact: Core | A test program without a `.stdout` counts as `ok` when it merely runs, so write the expected output before trusting a green new test (2027-01-02, 86cb2a7906)
