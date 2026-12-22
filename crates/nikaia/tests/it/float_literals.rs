//! **A float literal is an `f64`** (#503): `f64` is the only float type
//! (Part I 2.2), so a `let` without an annotation whose value is `0.0` is one,
//! and so is everything computed from it. It used to be unknown, as an integer
//! literal is until a use decides it, and a wrong use of it reached `rustc`.

use crate::common;
use nikaia::testing::check::Finding;
use nikaia::testing::contracts::{Ledger, LedgerOps, STD};
use nikaia::testing::parser::parse_to_ast;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

fn findings(source: &str) -> Vec<Finding> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = common::infer(&parsed);
    let library = Ledger::parse(STD).expect("std's shipped ledger parses");
    common::checked(&parsed, &own, &library).findings
}

/// `let mut px = 0.0`, added to, checks; and it is an `f64` where a `let`
/// says something else.
#[test]
fn a_float_let_is_an_f64() {
    let fine = r#"
fn main() throws {
    let mut px = 0.0
    let mass = 2.0
    px = px + 1.5 * mass
    println(f"{px}")
}
"#;
    assert!(findings(fine).is_empty(), "{:#?}", findings(fine));
    let wrong = r#"
fn main() throws {
    let px = 0.0
    let n: i64 = px
    println(f"{n}")
}
"#;
    let found = findings(wrong);
    assert!(
        found
            .iter()
            .any(|f| f.code == "NK1103" && f.message.contains("`f64`")),
        "{found:#?}"
    );
}

/// `px + n` with an `i64` is the mixed-type refusal.
#[test]
fn a_float_let_and_an_integer_do_not_mix() {
    let source = r#"
fn main() throws {
    let px = 0.0
    let n: i64 = 3
    let sum = px + n
    println(f"{sum}")
}
"#;
    let found = findings(source);
    assert!(found.iter().any(|f| f.code == "NK1199"), "{found:#?}");
}

/// A list of float literals is a `Vec[f64]`, and its elements compare.
#[test]
fn a_list_of_floats_holds_f64s() {
    let fine = r#"
fn main() throws {
    let readings = [1.0, 2.5, 0.5]
    let mut peak = 0
    for day in 0..<readings.len() {
        if readings[day] > readings[peak] {
            peak = day
        }
    }
    println(f"{peak}")
}
"#;
    assert!(findings(fine).is_empty(), "{:#?}", findings(fine));
    let wrong = r#"
fn main() throws {
    let readings = [1.0, 2.5, 0.5]
    let first: bool = readings[0]
    println(f"{first}")
}
"#;
    let found = findings(wrong);
    assert!(
        found
            .iter()
            .any(|f| f.code == "NK1103" && f.message.contains("`f64`")),
        "{found:#?}"
    );
}

/// **An integer literal is no float** (Part I 2.4, #703): a number takes its
/// type among the integer types, so `2` where an `f64` is declared, handed or
/// met is refused in the position's own words, as the language below would
/// refuse the generated file.
#[test]
fn an_integer_literal_is_no_float() {
    let cases: [(&str, &str); 11] = [
        (
            "NK1103",
            "fn main() throws {\n    let x: f64 = 2\n    println(f\"{x}\")\n}\n",
        ),
        (
            "NK1102",
            "fn half(x: f64) -> f64 { return x / 2.0 }\nfn main() throws { println(f\"{half(3)}\") }\n",
        ),
        (
            "NK1103",
            "fn pick(c: bool) -> f64 {\n    let y: f64 = if c { 2 } else { 3.5 }\n    return y\n}\nfn main() throws { println(f\"{pick(true)}\") }\n",
        ),
        (
            "NK1104",
            "fn t() -> f64 { 3 }\nfn main() throws { println(f\"{t()}\") }\n",
        ),
        (
            "NK1104",
            "fn t() -> f64 { return -3 }\nfn main() throws { println(f\"{t()}\") }\n",
        ),
        (
            "NK1106",
            "struct P { a: f64 }\nfn main() throws {\n    let p = P { a: 3 }\n    println(f\"{p.a}\")\n}\n",
        ),
        (
            "NK1105",
            "fn main() throws {\n    let mut x: f64 = 1.5\n    x = 3\n    println(f\"{x}\")\n}\n",
        ),
        (
            "NK1199",
            "fn main() throws {\n    let x: f64 = 1.5\n    println(f\"{x * 2} {x > 0}\")\n}\n",
        ),
        (
            "NK1199",
            "fn main() throws {\n    let mut x: f64 = 1.5\n    x += 1\n    println(f\"{x}\")\n}\n",
        ),
        (
            "NK1154",
            "fn main() throws {\n    let v = [1.5, 2]\n    println(f\"{v.len()}\")\n}\n",
        ),
        (
            "NK1102",
            "fn half(x: f64) -> f64 { return x / 2.0 }\nfn main() throws {\n    let n = 2\n    println(f\"{half(n)}\")\n}\n",
        ),
    ];
    for (code, source) in cases {
        let found = findings(source);
        assert!(
            found.iter().any(|f| f.code == code),
            "{code} for\n{source}\n{found:#?}"
        );
    }
    let fine = "fn half(x: f64) -> f64 { return x / 2.0 }\nfn main() throws {\n    let x: f64 = 2.0\n    let n = 3\n    println(f\"{half(x * 2.0 + 1.5)} {n * 2} {-x}\")\n}\n";
    assert!(findings(fine).is_empty(), "{:#?}", findings(fine));
}

/// **A float written out takes `f32` where its use asks for one** (#728,
/// Part I 2.2): a `let`, an argument, a `return`, a field, a list and an
/// assignment. A name bound to one is an `f64` and stays one.
#[test]
fn a_float_literal_is_an_f32_where_one_is_asked() {
    let fine = "struct S { a: f32 }\n\
                fn half(x: f32) -> f32 { return x * 0.5 }\n\
                fn one() -> f32 { return -1.5 }\n\
                fn main() throws {\n    let y: f32 = 0.5\n    let s = S { a: 2.5 }\n    let v: Vec[f32] = [1.0, 2.25]\n    let o: f32? = 0.5\n    let mut m: f32 = 1.0\n    m = 2.0 * 0.5\n    println(f\"{y} {s.a} {v[0]} {o ?? 0.0} {half(3.0)} {one()} {m}\")\n}\n";
    assert!(findings(fine).is_empty(), "{:#?}", findings(fine));
    let wrong =
        "fn main() throws {\n    let x = 0.5\n    let y: f32 = x\n    println(f\"{y}\")\n}\n";
    assert!(
        findings(wrong).iter().any(|f| f.code == "NK1103"),
        "{:#?}",
        findings(wrong)
    );
}

/// **A list that mixes a float and an integer is told once** (#728): `NK1154`
/// about the list, and not `NK1103` about the `let` it goes into as well.
#[test]
fn a_mixed_list_is_only_nk1154() {
    for want in ["Vec[f64]", "Vec[i64]"] {
        let source = format!(
            "fn main() throws {{\n    let v: {want} = [1.0, 2]\n    println(f\"{{v.len()}}\")\n}}\n"
        );
        let codes: Vec<String> = findings(&source).into_iter().map(|f| f.code).collect();
        assert_eq!(codes, ["NK1154"], "{source}");
    }
}

/// **An `f32` mixes with no other number without `as`** (#736, Part I 2.2),
/// in a comparison as in arithmetic; a float written out beside one is one,
/// and a float written out beyond the `f32` range is `NK1116` in `as f32`.
#[test]
fn an_f32_mixes_only_through_as() {
    for (code, body) in [
        (
            "NK1199",
            "let a: f32 = 0.5\n    let k: f64 = 2.5\n    println(f\"{a < k}\")",
        ),
        (
            "NK1199",
            "let a: f32 = 0.5\n    let k: f64 = 2.5\n    println(f\"{a == k}\")",
        ),
        (
            "NK1199",
            "let a: f32 = 0.5\n    let k: f64 = 2.5\n    println(f\"{a + k}\")",
        ),
        (
            "NK1199",
            "let a: f32 = 0.5\n    let i: i64 = 2\n    println(f\"{a * i}\")",
        ),
        (
            "NK1199",
            "let k: f64 = 0.5\n    let i: i64 = 2\n    println(f\"{k < i}\")",
        ),
        ("NK1116", "let w = 1e40 as f32\n    println(f\"{w}\")"),
        ("NK1116", "let w = -1e40 as f32\n    println(f\"{w}\")"),
    ] {
        let source = format!("fn main() {{\n    {body}\n}}\n");
        let found = findings(&source);
        assert!(
            found.iter().any(|f| f.code == code),
            "{code} for\n{source}\n{found:#?}"
        );
    }
    let fine = "fn main() throws {\n    let a: f32 = 0.5\n    let k: f64 = 2.5\n    let i: i64 = 2\n    println(f\"{a == 0.5} {a < k as f32} {a as f64 < k} {a + 1.0} {i as f32 * a} {k as f32} {3.4e38 as f32}\")\n}\n";
    assert!(findings(fine).is_empty(), "{:#?}", findings(fine));
}

/// **A float written out beyond the `f32` range is `NK1116` in every `f32`
/// place** (#737, Part I 2.2), as it is in `as f32`: a `let`, an argument, a
/// `return`, a field, a list, an assignment and an operation beside an `f32`.
#[test]
fn a_float_beyond_f32_is_nk1116_in_every_f32_place() {
    for body in [
        "let w: f32 = 1e40\n    println(f\"{w}\")",
        "let w: f32 = -1e40\n    println(f\"{w}\")",
        "let w: f32 = 1e40 * 0.5\n    println(f\"{w}\")",
        "println(f\"{half(1e40)}\")",
        "let s = S { a: 1e40 }\n    println(f\"{s.a}\")",
        "let v: Vec[f32] = [1.0, 1e40]\n    println(f\"{v[0]}\")",
        "let o: f32? = 1e40\n    println(f\"{o ?? 0.0}\")",
        "let mut m: f32 = 1.0\n    m = 1e40\n    println(f\"{m}\")",
        "let a: f32 = 0.5\n    println(f\"{a + 1e40}\")",
    ] {
        let source = format!(
            "struct S {{ a: f32 }}\n\
             fn half(x: f32) -> f32 {{ return x * 0.5 }}\n\
             fn main() {{\n    {body}\n}}\n"
        );
        let found = findings(&source);
        assert!(
            found.iter().any(|f| f.code == "NK1116"),
            "NK1116 for\n{source}\n{found:#?}"
        );
    }
    let returned =
        "fn one() -> f32 { return 1e40 }\nfn main() throws {\n    println(f\"{one()}\")\n}\n";
    assert!(
        findings(returned).iter().any(|f| f.code == "NK1116"),
        "{:#?}",
        findings(returned)
    );
    let fine = "fn main() throws {\n    let w: f32 = 3.4e38\n    let v: Vec[f32] = [-3.4e38, 1e-50]\n    println(f\"{w} {v[0]} {w + 1.0}\")\n}\n";
    assert!(findings(fine).is_empty(), "{:#?}", findings(fine));
}
