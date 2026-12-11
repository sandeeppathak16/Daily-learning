
use std::fs;

#[derive(Clone)]
enum Operation {
    Add(i128),
    SubtractFrom(i128),
}

#[derive(Clone)]
enum Condition {
    GreaterThan(i128),
    LessThan(i128),
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

fn parse_instruction(line: &str) -> Instruction {
    let parts: Vec<&str> = line.split_whitespace().collect();

    let operation = match parts[3] {
        "+" => Operation::Add(parts[4].parse().unwrap()),
        "-" => Operation::SubtractFrom(parts[2].parse().unwrap()),
        _ => panic!("Invalid operation: {line}"),
    };

    let condition = if parts.len() > 5 {
        let value = parts[8].parse::<i128>().unwrap();

        match parts[7] {
            ">" => Some(Condition::GreaterThan(value)),
            "<" => Some(Condition::LessThan(value)),
            _ => panic!("Invalid condition: {line}"),
        }
    } else {
        None
    };

    Instruction {
        operation,
        condition,
    }
}

fn execute(instructions: &[Instruction], mut acc: i128) -> i128 {
    for instruction in instructions {
        let should_execute = match &instruction.condition {
            None => true,
            Some(Condition::GreaterThan(value)) => acc > *value,
            Some(Condition::LessThan(value)) => acc < *value,
        };

        if should_execute {
            match instruction.operation {
                Operation::Add(value) => acc += value,
                Operation::SubtractFrom(value) => acc = value - acc,
            }
        }
    }

    acc
}

fn reverse_operation(
    intervals: &[(i128, i128)],
    operation: &Operation,
) -> Vec<(i128, i128)> {
    intervals
        .iter()
        .map(|&(start, end)| match operation {
            Operation::Add(value) => {
                (start - value, end - value)
            }
            Operation::SubtractFrom(value) => {
                (value - end, value - start)
            }
        })
        .collect()
}

fn intersect(
    intervals: &[(i128, i128)],
    min: i128,
    max: i128,
) -> Vec<(i128, i128)> {
    intervals
        .iter()
        .filter_map(|&(start, end)| {
            let left = start.max(min);
            let right = end.min(max);

            if left <= right {
                Some((left, right))
            } else {
                None
            }
        })
        .collect()
}

fn normalize(mut intervals: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    intervals.sort_unstable();

    let mut result: Vec<(i128, i128)> = Vec::new();

    for (start, end) in intervals {
        if let Some(last) = result.last_mut() {
            if start <= last.1.saturating_add(1) {
                last.1 = last.1.max(end);
                continue;
            }
        }

        result.push((start, end));
    }

    result
}

fn solve(
    instructions: &[Instruction],
    target: i128,
) -> Vec<(i128, i128)> {
    let mut intervals = vec![(target, target)];

    for instruction in instructions.iter().rev() {
        match &instruction.condition {
            None => {
                intervals = reverse_operation(
                    &intervals,
                    &instruction.operation,
                );
            }

            Some(Condition::GreaterThan(value)) => {
                let true_intervals = reverse_operation(
                    &intervals,
                    &instruction.operation,
                );

                let true_intervals = intersect(
                    &true_intervals,
                    value.saturating_add(1),
                    i128::MAX,
                );

                let false_intervals = intersect(
                    &intervals,
                    i128::MIN,
                    *value,
                );

                intervals = true_intervals
                    .into_iter()
                    .chain(false_intervals)
                    .collect();
            }

            Some(Condition::LessThan(value)) => {
                let true_intervals = reverse_operation(
                    &intervals,
                    &instruction.operation,
                );

                let true_intervals = intersect(
                    &true_intervals,
                    i128::MIN,
                    value.saturating_sub(1),
                );

                let false_intervals = intersect(
                    &intervals,
                    *value,
                    i128::MAX,
                );

                intervals = true_intervals
                    .into_iter()
                    .chain(false_intervals)
                    .collect();
            }
        }

        intervals = normalize(intervals);
    }

    intervals
}

fn main() {
    let input = fs::read_to_string("11.txt").unwrap();

    let instructions: Vec<Instruction> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(parse_instruction)
        .collect();

    let part1 = execute(&instructions, 2026);

    println!("Part 1: {}", part1);

    let intervals = solve(&instructions, 2026);

    let count: i128 = intervals
        .iter()
        .map(|(start, end)| end - start + 1)
        .sum();

    println!("Part 2: {}", count);
}
