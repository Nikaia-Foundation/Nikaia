// The Rust control of the VCF benchmark (#4145): the algorithm of
// `benches/vcf/nikaia-vcf/src/main.nika`, line for line, in plain Rust: a
// `BufReader` over standard input and `read_until(b'\n')` into one reused
// buffer, no crate. It prints the same nine counts in the same form, so its
// output is compared byte for byte with the Nikaia program's.
//
//     rustc --edition 2021 -C opt-level=3 -C codegen-units=1 -o vcf.rust control.rs
//     vcf.rust --stats < file.vcf
//
// One difference the benchmark's input never reaches: nikaia-vcf counts a
// line longer than 256 MiB from its head, this program reads it whole.

use std::io::{self, BufRead, BufReader, Write};

const TAB: u8 = 9;

const T_SNP: i64 = 1;
const T_MNP: i64 = 2;
const T_INDEL: i64 = 4;
const T_OTHER: i64 = 8;
const T_BND: i64 = 16;
const T_OVERLAP: i64 = 32;

fn upper(b: u8) -> u8 {
    if b.is_ascii_lowercase() {
        b - 32
    } else {
        b
    }
}

fn same(a: u8, b: u8) -> bool {
    upper(a) == upper(b)
}

// The type of one ALT against REF, as nikaia-vcf's `alt_type`.
fn alt_type(r: &[u8], a: &[u8]) -> i64 {
    let rn = r.len();
    let an = a.len();
    if an == 1 && a[0] == b'*' {
        return T_OVERLAP;
    }
    if an == 1 && a[0] == b'.' {
        return 0;
    }
    if rn == 1 && an == 1 {
        if r[0] == a[0] || a[0] == b'X' {
            return 0;
        }
        return T_SNP;
    }
    if an > 0 && a[0] == b'<' {
        if an == 3 && (a[1] == b'X' || a[1] == b'*') && a[2] == b'>' {
            return 0;
        }
        if a == b"<NON_REF>" {
            return 0;
        }
        return T_OTHER;
    }
    if an > 0 && (a[0] == b'[' || a[0] == b']') {
        return T_BND;
    }
    let mut i = 0;
    while i < rn && i < an && same(r[i], a[i]) {
        i += 1;
    }
    if i == rn && i == an {
        return 0;
    }
    if i == rn {
        if a[i] == b'[' || a[i] == b']' {
            return T_BND;
        }
        return T_INDEL;
    }
    if i == an {
        return T_INDEL;
    }
    let mut re = rn - 1;
    let mut ae = an - 1;
    while re > i && ae > i && same(r[re], a[ae]) {
        re -= 1;
        ae -= 1;
    }
    if ae == i {
        if re == i {
            return T_SNP;
        }
        return if same(r[re], a[ae]) { T_INDEL } else { T_OTHER };
    }
    if re == i {
        return if same(r[re], a[ae]) { T_INDEL } else { T_OTHER };
    }
    if re - i == ae - i {
        return T_MNP;
    }
    T_OTHER
}

#[derive(Default)]
struct Stats {
    samples: i64,
    records: i64,
    no_alts: i64,
    snps: i64,
    mnps: i64,
    indels: i64,
    others: i64,
    multi: i64,
    multi_snp: i64,
}

// One line, without its `\n`, into the running counts.
fn count_line(b: &[u8], s: &mut Stats) {
    let mut n = b.len();
    if n > 0 && b[n - 1] == b'\r' {
        n -= 1;
    }
    if n == 0 {
        return;
    }
    if b[0] == b'#' {
        if n > 1 && b[1] == b'C' {
            let tabs = b[..n].iter().filter(|&&c| c == TAB).count() as i64;
            s.samples = if tabs >= 9 { tabs - 8 } else { 0 };
        }
        return;
    }
    let mut col = 0;
    let (mut ref_s, mut ref_e, mut alt_s, mut alt_e) = (0, 0, 0, 0);
    let mut start = 0;
    let mut k = 0;
    while k <= n {
        if k == n || b[k] == TAB {
            if col == 3 {
                ref_s = start;
                ref_e = k;
            } else if col == 4 {
                alt_s = start;
                alt_e = k;
                break;
            }
            col += 1;
            start = k + 1;
        }
        k += 1;
    }
    if col < 4 {
        return;
    }
    s.records += 1;
    let r = &b[ref_s..ref_e];
    let mut kinds = 0;
    let mut n_alt = 0;
    let mut a0 = alt_s;
    let mut j = alt_s;
    while j <= alt_e {
        if j == alt_e || b[j] == b',' {
            kinds |= alt_type(r, &b[a0..j]);
            n_alt += 1;
            a0 = j + 1;
        }
        j += 1;
    }
    if kinds == 0 {
        s.no_alts += 1;
    }
    if kinds & T_SNP != 0 {
        s.snps += 1;
    }
    if kinds & T_MNP != 0 {
        s.mnps += 1;
    }
    if kinds & T_INDEL != 0 {
        s.indels += 1;
    }
    if kinds & T_OTHER != 0 {
        s.others += 1;
    }
    if n_alt > 1 {
        s.multi += 1;
        if kinds == T_SNP {
            s.multi_snp += 1;
        }
    }
}

fn main() -> io::Result<()> {
    let mut s = Stats::default();
    let mut input = BufReader::new(io::stdin().lock());
    let mut line = Vec::new();
    loop {
        line.clear();
        if input.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        let end = if line.last() == Some(&b'\n') {
            line.len() - 1
        } else {
            line.len()
        };
        count_line(&line[..end], &mut s);
    }
    let mut out = io::stdout().lock();
    writeln!(out, "samples\t{}", s.samples)?;
    writeln!(out, "records\t{}", s.records)?;
    writeln!(out, "no-ALTs\t{}", s.no_alts)?;
    writeln!(out, "SNPs\t{}", s.snps)?;
    writeln!(out, "MNPs\t{}", s.mnps)?;
    writeln!(out, "indels\t{}", s.indels)?;
    writeln!(out, "others\t{}", s.others)?;
    writeln!(out, "multiallelic sites\t{}", s.multi)?;
    writeln!(out, "multiallelic SNP sites\t{}", s.multi_snp)?;
    Ok(())
}
