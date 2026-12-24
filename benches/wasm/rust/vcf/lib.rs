// The VCF counter in Rust as a library (#4750): the counting is
// `benches/vcf/control.rs`, unchanged, fed in chunks as
// `benches/wasm/nikaia/vcf/main.nika` is. The line ends are found with
// `memchr`, the crate Nikaia's `find_all` uses, and a line that lies whole in
// a chunk is counted where it is.
#![allow(dead_code)]
include!("../../../vcf/control.rs");
include!("../abi.rs");

pub struct Bench {
    tail: Vec<u8>,
    stats: Stats,
}

impl Bench {
    fn new() -> Bench {
        Bench {
            tail: Vec::new(),
            stats: Stats::default(),
        }
    }

    fn feed(&mut self, chunk: &[u8]) {
        let mut start = 0;
        for end in memchr::memchr_iter(b'\n', chunk) {
            if self.tail.is_empty() {
                count_line(&chunk[start..end], &mut self.stats);
            } else {
                self.tail.extend_from_slice(&chunk[start..end]);
                count_line(&self.tail, &mut self.stats);
                self.tail.clear();
            }
            start = end + 1;
        }
        self.tail.extend_from_slice(&chunk[start..]);
    }

    fn report(&mut self) -> String {
        if !self.tail.is_empty() {
            count_line(&self.tail, &mut self.stats);
            self.tail.clear();
        }
        let s = &self.stats;
        format!(
            "samples\t{}\nrecords\t{}\nno-ALTs\t{}\nSNPs\t{}\nMNPs\t{}\nindels\t{}\nothers\t{}\n\
             multiallelic sites\t{}\nmultiallelic SNP sites\t{}\n",
            s.samples,
            s.records,
            s.no_alts,
            s.snps,
            s.mnps,
            s.indels,
            s.others,
            s.multi,
            s.multi_snp
        )
    }
}
