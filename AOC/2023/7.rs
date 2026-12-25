
use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("7.txt").unwrap();

    let cards_bid: Vec<(String, i64)> = input
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            (parts[0].to_string(), parts[1].parse().unwrap())
        })
        .collect();

    let card_values: HashMap<char, u32> = HashMap::from([
        ('2', 1),
        ('3', 2),
        ('4', 3),
        ('5', 4),
        ('6', 5),
        ('7', 6),
        ('8', 7),
        ('9', 8),
        ('T', 9),
        ('J', 10),
        ('Q', 11),
        ('K', 12),
        ('A', 13),
    ]);

    let mut cards_bid_score: Vec<(String, i64, i64)> = Vec::new();

    for (card, bid) in &cards_bid {
        let mut score: i64 = 0;

        for (i, ch) in card.chars().enumerate() {
            let value = *card_values.get(&ch).unwrap() as i64;

            score += value + ((i as i64 + 1) * value);
        }

        cards_bid_score.push((card.to_string(), *bid, score));
    }

    cards_bid_score.sort_by_key(|item| item.2);

    for (card, bid, score) in &cards_bid_score {
        println!("Card: {}, Bid: {}, Score: {}", card, bid, score);
    }
}
