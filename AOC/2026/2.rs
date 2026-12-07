
use std::collections::HashMap;
use std::fs;

fn solve(part: u8) -> usize {
    let input = fs::read_to_string("2.txt").expect("Unable to read file");

    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let preferences: HashMap<char, Vec<char>> = HashMap::from([
        ('r', vec!['r', 'v', 'b', 'g', 'y', 'o']),
        ('o', vec!['o', 'r', 'v', 'b', 'g', 'y']),
        ('y', vec!['y', 'o', 'r', 'v', 'b', 'g']),
        ('g', vec!['g', 'y', 'o', 'r', 'v', 'b']),
        ('b', vec!['b', 'g', 'y', 'o', 'r', 'v']),
        ('v', vec!['v', 'b', 'g', 'y', 'o', 'r']),
    ]);

    let mut frequency: HashMap<char, usize> = HashMap::new();

    for color in input.trim().chars() {
        *frequency.entry(color).or_insert(0) += 1;
    }

    let mut current_position = 'r';
    let mut total_steps = 0;

    if part == 1 {
        for next in input.trim().chars() {
            let current_index = waypoints.iter()
                .position(|&c| c == current_position)
                .unwrap();

            let next_index = waypoints.iter()
                .position(|&c| c == next)
                .unwrap();

            let steps = (next_index + waypoints.len() - current_index)
                % waypoints.len();

            total_steps += if steps == 0 { 6 } else { steps };

            current_position = next;
        }
    } else {
        while frequency.values().any(|&count| count > 0) {
            let preferred = preferences.get(&current_position).unwrap();

            let next = *preferred.iter()
                .find(|&&color| frequency.get(&color).unwrap_or(&0) > &0)
                .unwrap();

            *frequency.get_mut(&next).unwrap() -= 1;

            let current_index = waypoints.iter()
                .position(|&c| c == current_position)
                .unwrap();

            let next_index = waypoints.iter()
                .position(|&c| c == next)
                .unwrap();

            let steps = (next_index + waypoints.len() - current_index)
                % waypoints.len();

            total_steps += if steps == 0 { 6 } else { steps };

            current_position = next;
        }
    }

    total_steps
}

fn main() {
    println!("Part 1: {}", solve(1));
    println!("Part 2: {}", solve(2));
}
