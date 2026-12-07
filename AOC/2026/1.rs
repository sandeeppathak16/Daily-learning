
use std::collections::HashMap;
use std::fs;

fn solve() -> (u64, u64) {
    let input = fs::read_to_string("1.txt").expect("Unable to read file");

    let mut frequency: HashMap<u64, u64> = HashMap::new();

    for line in input.lines() {
        let num: u64 = line.trim().parse().expect("Invalid number");
        *frequency.entry(num).or_insert(0) += 1;
    }

    let mut counts: Vec<(u64, u64)> = frequency.into_iter().collect();

    counts.sort_by(|a, b| b.1.cmp(&a.1));

    let most_common: u64 = counts.iter()
        .take(3)
        .map(|(num, _)| num)
        .product();

    let least_common: u64 = counts.iter()
        .rev()
        .take(3)
        .map(|(num, _)| num)
        .product();

    (most_common, least_common)
}

fn main() {
    let (most_common, least_common) = solve();

    println!("Three most common product: {}", most_common);
    println!("Three least common product: {}", least_common);
}
