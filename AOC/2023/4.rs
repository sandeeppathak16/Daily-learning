use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("4.txt")
        .expect("Unable to read given file");

    let parse_input: Vec<(Vec<i64>, Vec<i64>)> = input
        .lines()
        .map(|line| {
            let numbers = line.split_once(':').unwrap().1;

            let (winning, yours) = numbers.split_once('|').unwrap();

            let parse_numbers = |s: &str| -> Vec<i64> {
                s.split_whitespace()
                    .map(|x| x.parse().unwrap())
                    .collect()
            };

            (parse_numbers(winning), parse_numbers(yours))
        })
        .collect();
    
    let mut ans: i64 = 0;
    let mut index: i32 = 0;
    let mut map: HashMap<i32, i32> = HashMap::new();

    for (winning_number, number_you_have) in &parse_input {

        let mut count: u32 = 0;

        for num in number_you_have {
            if winning_number.contains(&num) {
                count += 1;
            }
        }

        let value = map.get(&index).copied().unwrap_or(0) + 1;

        for i in index + 1..index + count as i32 + 1 {
            *map.entry(i).or_insert(0) += value;
        }

        if count > 0 {
            ans += 2_i64.pow(count - 1);
        }

        index += 1;
    }

    let ans2 = parse_input.len() as i32 + map.values().sum::<i32>();

    println!("Part1 answer: {}", ans);
    println!("Part2 answer: {}", ans2);
}