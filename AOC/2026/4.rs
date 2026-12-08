
use std::fs;

fn min_instruction_length(barcode: &[char]) -> usize {
    let n = barcode.len();

    for pattern_length in 1..=n {
        let mut instructions = vec![None; pattern_length];
        let mut valid = true;

        for (index, &color) in barcode.iter().enumerate() {
            if color == '?' {
                continue;
            }

            let position = index % pattern_length;

            match instructions[position] {
                None => instructions[position] = Some(color),
                Some(existing) if existing != color => {
                    valid = false;
                    break;
                }
                _ => {}
            }
        }

        if valid {
            return pattern_length;
        }
    }

    n
}

fn solve(part: u8) -> usize {
    let input = fs::read_to_string("4.txt")
        .expect("Unable to read file");

    match part {
        1 => input
            .lines()
            .map(|line| {
                let barcode: Vec<char> = line.trim().chars().collect();
                min_instruction_length(&barcode)
            })
            .sum(),

        2 => {
            let barcode: Vec<char> = input
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();

            min_instruction_length(&barcode)
        }

        _ => panic!("Invalid part"),
    }
}

fn main() {
    println!("Part 1: {}", solve(1));
    println!("Part 2: {}", solve(2));
}
