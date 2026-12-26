// The patterns counted (#4077), read by `build.rs` (which writes their
// automata as code) and by `main.rs` (which makes their inputs): a name, the
// pattern, and one text it matches, planted into the generated input.
//
// The first four grow the number of states in one shape (digits and `-`);
// the last three are the shapes of item 2: a long literal, a state looping on
// a byte set, an alternation of literals.
pub const PATTERNS: &[(&str, &str, &str)] = &[
    ("s3", "[0-9]-[0-9]", "4-2"),
    ("date", "[0-9]{4}-[0-9]{2}-[0-9]{2}", "2024-05-17"),
    ("s30", "[0-9]{2}(-[0-9]{2}){9}", "10-11-12-13-14-15-16-17-18-19"),
    (
        "s100",
        "[0-9]{2}(-[0-9]{2}){32}",
        "10-11-12-13-14-15-16-17-18-19-20-21-22-23-24-25-26-27-28-29-30-31-32-33-34-35-36-37-38-39-40-41-42",
    ),
    ("literal", "hello world", "hello world"),
    ("byteset", "[a-z]+@", "user@"),
    ("alt", "foo|bar|baz", "baz"),
];
