
use std::fs;
use std::collections::HashMap;
use std::sync::LazyLock;


// part 1 card values
// static CARD_VALUES: LazyLock<HashMap<char, u32>> = LazyLock::new(|| {
//     HashMap::from([
//         ('2', 1),
//         ('3', 2),
//         ('4', 3),
//         ('5', 4),
//         ('6', 5),
//         ('7', 6),
//         ('8', 7),
//         ('9', 8),
//         ('T', 9),
//         ('J', 10),
//         ('Q', 11),
//         ('K', 12),
//         ('A', 13),
//     ])
// });


//part 2 card values
static CARD_VALUES: LazyLock<HashMap<char, u32>> = LazyLock::new(|| {
    HashMap::from([
        ('J', 1),
        ('2', 2),
        ('3', 3),
        ('4', 4),
        ('5', 5),
        ('6', 6),
        ('7', 7),
        ('8', 8),
        ('9', 9),
        ('T', 10),
        ('Q', 11),
        ('K', 12),
        ('A', 13),
    ])
});

fn get_bigger_hand<'a>(
    first: &'a str,
    second: &'a str,
) -> &'a str {

    let mut first_hand_count: HashMap<char, i32> = HashMap::new();
    let mut second_hand_count: HashMap<char, i32> = HashMap::new();

    for c in first.chars() {
        *first_hand_count.entry(c).or_insert(0) += 1;
    }

    for c in second.chars() {
        *second_hand_count.entry(c).or_insert(0) += 1;
    }

    let mut first_hand_count_values: Vec<i32> =
        first_hand_count.values().copied().collect();

    let mut second_hand_count_values: Vec<i32> =
        second_hand_count.values().copied().collect();

    first_hand_count_values.sort_by(|a, b| b.cmp(a));
    second_hand_count_values.sort_by(|a, b| b.cmp(a));

    if first_hand_count_values > second_hand_count_values {
        return first;
    } else if second_hand_count_values > first_hand_count_values {
        return second;
    }

    for (a, b) in first.chars().zip(second.chars()) {
        let a_value = CARD_VALUES.get(&a).unwrap();
        let b_value = CARD_VALUES.get(&b).unwrap();

        if a_value > b_value {
            return first;
        } else if b_value > a_value {
            return second;
        }
    }

    first
}


fn get_bigger_hand_part2<'a>(
    first: &'a str,
    second: &'a str,
) -> &'a str {

    let mut first_hand_count: HashMap<char, i32> = HashMap::new();
    let mut second_hand_count: HashMap<char, i32> = HashMap::new();

    for c in first.chars() {
        *first_hand_count.entry(c).or_insert(0) += 1;
    }

    for c in second.chars() {
        *second_hand_count.entry(c).or_insert(0) += 1;
    }

    if let Some(&joker_count) = first_hand_count.get(&'J') {

        let max_key = first_hand_count
            .iter()
            .filter(|(&key, _)| key != 'J')
            .max_by_key(|(_, value)| *value)
            .map(|(&key, _)| key);

        if let Some(key) = max_key {
            *first_hand_count.get_mut(&key).unwrap() += joker_count;
            first_hand_count.remove(&'J');
        }
    }

    if let Some(&joker_count) = second_hand_count.get(&'J') {

        let max_key = second_hand_count
            .iter()
            .filter(|(&key, _)| key != 'J')
            .max_by_key(|(_, value)| *value)
            .map(|(&key, _)| key);

        if let Some(key) = max_key {
            *second_hand_count.get_mut(&key).unwrap() += joker_count;
            second_hand_count.remove(&'J');
        }
    }

    let mut first_hand_count_values: Vec<i32> =
        first_hand_count.values().copied().collect();

    let mut second_hand_count_values: Vec<i32> =
        second_hand_count.values().copied().collect();

    first_hand_count_values.sort_by(|a, b| b.cmp(a));
    second_hand_count_values.sort_by(|a, b| b.cmp(a));

    if first_hand_count_values > second_hand_count_values {
        return first;
    } else if second_hand_count_values > first_hand_count_values {
        return second;
    }

    for (a, b) in first.chars().zip(second.chars()) {
        let a_value = CARD_VALUES.get(&a).unwrap();
        let b_value = CARD_VALUES.get(&b).unwrap();

        if a_value > b_value {
            return first;
        } else if b_value > a_value {
            return second;
        }
    }

    first
}


fn merge(
    cards_bid: &mut Vec<(String, i64)>,
    left: usize,
    mid: usize,
    right: usize,
    part: usize
) {
    let mut left_part: Vec<(String, i64)> = Vec::new();
    let mut right_part: Vec<(String, i64)> = Vec::new();

    for i in left..=mid {
        left_part.push(cards_bid[i].clone());
    }

    for i in mid + 1..=right {
        right_part.push(cards_bid[i].clone());
    }

    let mut left_index = 0;
    let mut right_index = 0;
    let mut write_index = left;

    while left_index < left_part.len() && right_index < right_part.len() {
        let first = &left_part[left_index].0;
        let second = &right_part[right_index].0;

        let bigger = if part == 1 {
            get_bigger_hand(first, second)
        } else {
            get_bigger_hand_part2(first, second)
        };

        if bigger == first {
            cards_bid[write_index] = right_part[right_index].clone();
            right_index += 1;
        } else {
            cards_bid[write_index] = left_part[left_index].clone();
            left_index += 1;
        }

        write_index += 1;
    }

    while left_index < left_part.len() {
        cards_bid[write_index] = left_part[left_index].clone();
        write_index += 1;
        left_index += 1;
    }

    while right_index < right_part.len() {
        cards_bid[write_index] = right_part[right_index].clone();
        write_index += 1;
        right_index += 1;
    }
}


fn merge_sort(
    cards_bid: &mut Vec<(String, i64)> , 
    left: usize, 
    right: usize,
    part: usize
) {
    if left >= right {
        return
    }

    let mid = left + (right - left) / 2;

    merge_sort(cards_bid, left, mid, part);
    merge_sort(cards_bid, mid + 1, right, part);

    merge(cards_bid, left, mid, right, part);
}


fn calculate_winnings(cards_bid: &mut Vec<(String, i64)>, part: usize) -> i64 {
    if !cards_bid.is_empty() {
        let right = cards_bid.len() - 1;
        merge_sort(cards_bid, 0, right, part);
    }

    cards_bid
        .iter()
        .enumerate()
        .map(|(i, (_, bid))| bid * (i + 1) as i64)
        .sum()
}

fn main() {
    let input = fs::read_to_string("7.txt").unwrap();

    let mut cards_bid: Vec<(String, i64)> = input
        .lines()
        .map(|line| {
            let mut parts = line.split_whitespace();

            let hand = parts.next().unwrap().to_string();
            let bid = parts.next().unwrap().parse::<i64>().unwrap();

            (hand, bid)
        })
        .collect();

    let part1 = calculate_winnings(&mut cards_bid, 1);
    println!("Part 1 answer: {}", part1);

    let part2 = calculate_winnings(&mut cards_bid, 2);
    println!("Part 2 answer: {}", part2);
}