struct Pair {
    left: i64,
}
fn half(n: i64) -> i64 {
    if n > 2 {
        return n / 2;
    }
    n
}
fn main() {
    let p = Pair { left: 5 };
    println!("{}", half(p.left));
}
pub const SITES: Sites = Sites {
sites: &[
    (1, 0, 2),
    (4, 0, 7),
    (5, 0, 8),
    (10, 0, 14),
],
};
struct Sites { sites: &'static [(u32, u32, u32)] }
