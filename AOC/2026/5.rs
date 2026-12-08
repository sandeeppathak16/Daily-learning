
use std::collections::VecDeque;
use std::fs;

const MAX_VALUE: usize = 9999;

#[derive(Debug)]
enum Button {
    Append(u128),
    Multiply(u128),
    Divide(u128),
    Replace(char, char),
    Octal,
    Backspace,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| {
            let value = token
                .trim_start_matches('[')
                .trim_end_matches(']');

            if value == "oct" {
                Button::Octal
            } else if value == "bksp" {
                Button::Backspace
            } else if let Some(number) = value.strip_prefix('*') {
                Button::Multiply(number.parse().unwrap())
            } else if let Some(number) = value.strip_prefix('/') {
                Button::Divide(number.parse().unwrap())
            } else if let Some((from, to)) = value.split_once("->") {
                Button::Replace(
                    from.parse().unwrap(),
                    to.parse().unwrap(),
                )
            } else {
                Button::Append(value.parse().unwrap())
            }
        })
        .collect()
}

fn apply_button(value: usize, button: &Button) -> usize {
    let value = value as u128;

    let result = match button {
        Button::Append(number) => {
            if value == 0 {
                Some(*number)
            } else {
                let digits = number.to_string().len() as u32;

                10u128.checked_pow(digits)
                    .and_then(|multiplier| value.checked_mul(multiplier))
                    .and_then(|v| v.checked_add(*number))
            }
        }

        Button::Multiply(number) => value.checked_mul(*number),

        Button::Divide(number) => {
            if *number == 0 {
                None
            } else {
                Some(value / number)
            }
        }

        Button::Replace(from, to) => {
            value.to_string()
                .replace(*from, &to.to_string())
                .parse()
                .ok()
        }

        Button::Octal => {
            format!("{:o}", value).parse().ok()
        }

        Button::Backspace => Some(value / 10),
    };

    match result {
        Some(next) if next <= MAX_VALUE as u128 => next as usize,
        _ => value as usize,
    }
}

fn solve(part: u8) -> usize {
    let input = fs::read_to_string("5.txt")
        .expect("Unable to read file");

    let buttons = parse_buttons(&input);

    let mut min_depth = [usize::MAX; MAX_VALUE + 1];
    let mut queue = VecDeque::new();

    min_depth[0] = 0;
    queue.push_back((0usize, 0usize));

    while let Some((value, depth)) = queue.pop_front() {
        if part == 1 && depth == 3 {
            continue;
        }

        for button in &buttons {
            let next = apply_button(value, button);
            let next_depth = depth + 1;

            if next_depth < min_depth[next] {
                min_depth[next] = next_depth;
                queue.push_back((next, next_depth));
            }
        }
    }

    min_depth
        .iter()
        .enumerate()
        .filter(|(_, depth)| **depth != usize::MAX)
        .map(|(value, _)| value)
        .sum()
}

fn main() {
    println!("Part 1: {}", solve(1));
    println!("Part 2: {}", solve(2));
}
