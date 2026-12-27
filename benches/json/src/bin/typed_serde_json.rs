//! The records of the JSON file named on the command line deserialised into
//! `Vec<Record>` with `serde_json::from_slice`, every text a `String` of its
//! own, and a summary of them printed (README, *The output*).
use serde::Deserialize;

#[derive(Deserialize)]
struct Line {
    sku: String,
    count: i64,
    price: f64,
}

#[derive(Deserialize)]
struct Record {
    id: i64,
    name: String,
    score: f64,
    active: bool,
    note: Option<String>,
    lines: Vec<Line>,
}

fn main() {
    let path = std::env::args().nth(1).expect("a records file");
    let input = std::fs::read(path).expect("a file");
    let records: Vec<Record> = serde_json::from_slice(&input).expect("records");
    let (mut ids, mut texts, mut score, mut active) = (0i64, 0usize, 0f64, 0);
    let (mut notes, mut lines, mut counts, mut price) = (0, 0, 0i64, 0f64);
    for r in &records {
        ids += r.id;
        texts += r.name.len();
        score += r.score;
        active += usize::from(r.active);
        if let Some(note) = &r.note {
            notes += 1;
            texts += note.len();
        }
        for l in &r.lines {
            lines += 1;
            texts += l.sku.len();
            counts += l.count;
            price += l.price;
        }
        if r.id % 1000 == 0 {
            let note = r.note.as_deref().unwrap_or("-");
            println!("{} {} {} {} {note}", r.id, r.name, r.score, r.active);
            for l in &r.lines {
                println!("  {} {} {}", l.sku, l.count, l.price);
            }
        }
    }
    println!(
        "{} records, ids {ids}, texts {texts}, score {score}, active {active}",
        records.len()
    );
    println!("notes {notes}, lines {lines}, counts {counts}, price {price}");
}
