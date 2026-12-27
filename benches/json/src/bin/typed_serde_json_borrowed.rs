//! The records of the JSON file named on the command line deserialised into
//! `Vec<Record>` with `serde_json::from_slice`, a text without escapes
//! borrowed from the input as Nikaia's typed read views it, and a summary of
//! them printed (README, *The output*).
use serde::Deserialize;
use std::borrow::Cow;

#[derive(Deserialize)]
struct Line<'a> {
    #[serde(borrow)]
    sku: Cow<'a, str>,
    count: i64,
    price: f64,
}

#[derive(Deserialize)]
struct Record<'a> {
    id: i64,
    #[serde(borrow)]
    name: Cow<'a, str>,
    score: f64,
    active: bool,
    #[serde(borrow)]
    note: Option<Cow<'a, str>>,
    lines: Vec<Line<'a>>,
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
