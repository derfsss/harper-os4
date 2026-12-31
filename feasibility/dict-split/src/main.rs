//! Feasibility test: where the dictionary's start-up time goes, step by
//! step, with harper-core's public functions (the steps of
//! `FstDictionary::curated`).

use std::time::Instant;

use harper_core::spell::{CanonicalWordId, Dictionary, FstDictionary, MutableDictionary};
use harper_core::{CharString, DictWordMetadata};

fn lap(what: &str, since: &mut Instant) {
    println!("{:>8.3} s  {what}", since.elapsed().as_secs_f64());
    *since = Instant::now();
}

fn main() {
    // The same on every machine, or data made on one cannot be used on another.
    let probe: Vec<char> = "harper".chars().collect();
    println!("word id of \"harper\": {:016x}", CanonicalWordId::from_word_chars(&probe).hash);
    let start = Instant::now();
    let mut at = Instant::now();
    let words = MutableDictionary::curated();
    lap("word list read and expanded", &mut at);
    println!("           {} words", words.word_count());

    let copy = (*words).clone();
    lap("the word map copied", &mut at);
    drop(copy);
    lap("the copy dropped", &mut at);

    let mut list: Vec<(CharString, DictWordMetadata)> =
        words.words_iter().map(|w| (w.iter().copied().collect(), words.get_word_metadata(w).unwrap().into_owned())).collect();
    lap("a list of words with their metadata", &mut at);
    list.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
    list.dedup_by(|(a, _), (b, _)| a == b);
    lap("the list sorted", &mut at);

    let mut builder = fst::MapBuilder::memory();
    for (chars, _) in list.iter() {
        let word = chars.iter().collect::<String>();
        builder.insert(word, CanonicalWordId::from_word_chars(chars).hash).expect("order");
    }
    let bytes = builder.into_inner().unwrap();
    lap("the FST built", &mut at);
    println!("           {} bytes of FST", bytes.len());
    let _map = fst::Map::new(bytes).unwrap();
    lap("the FST opened from its bytes", &mut at);

    let mut second = MutableDictionary::new();
    second.extend_words(list.iter().cloned());
    lap("a second word map made from the list", &mut at);

    drop(second);
    lap("that map dropped", &mut at);

    // What a stored dictionary would cost: the sorted list and the FST
    // written to a file once, then read back and made into a word map.
    let path = std::env::args().nth(1).unwrap_or_else(|| "dict-split.cache".into());
    let config = bincode::config::standard();
    let stored = bincode::serde::encode_to_vec(&list, config).expect("encode");
    lap("the list encoded", &mut at);
    println!("           {} bytes of list", stored.len());
    std::fs::write(&path, &stored).expect("write");
    lap("written to the file", &mut at);
    drop(stored);
    drop(list);
    at = Instant::now();
    let read = std::fs::read(&path).expect("read");
    lap("read from the file", &mut at);
    let (back, _): (Vec<(CharString, DictWordMetadata)>, usize) = bincode::serde::decode_from_slice(&read, config).expect("decode");
    lap("the list decoded", &mut at);
    let mut third = MutableDictionary::new();
    let count = back.len();
    third.extend_words(back);
    lap("a word map made from it", &mut at);
    println!("           {} words, the same map as the curated one: {}", count, third.word_count() == words.word_count());
    let _ = std::fs::remove_file(&path);

    let whole = Instant::now();
    let _fst = FstDictionary::curated();
    println!("{:>8.3} s  FstDictionary::curated after that", whole.elapsed().as_secs_f64());
    println!("{:>8.3} s  in all", start.elapsed().as_secs_f64());
}
