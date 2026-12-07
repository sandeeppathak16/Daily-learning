
use std::fs;

fn solve(part: u8) -> usize {
    let input = fs::read_to_string("3.txt").expect("Unable to read file");

    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;

    let mut total_squares = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r as usize][c as usize] != '#' {
                continue;
            }

            for dr in -rows..rows {
                for dc in -cols..cols {
                    if dr == 0 && dc == 0 {
                        continue;
                    }

                    if part == 1 && !(dr > 0 && dc == 0) {
                        continue;
                    }

                    let directions: &[isize] = if part == 1 {
                        &[1]
                    } else {
                        &[-1, 1]
                    };

                    for &direction in directions {
                        let r2 = r + dr;
                        let c2 = c + dc;

                        let r3 = r - direction * dc;
                        let c3 = c + direction * dr;

                        let r4 = r2 - direction * dc;
                        let c4 = c2 + direction * dr;

                        let corners = [
                            (r2, c2),
                            (r3, c3),
                            (r4, c4),
                        ];

                        if corners.iter().all(|&(row, col)| {
                            row >= 0
                                && row < rows
                                && col >= 0
                                && col < cols
                                && grid[row as usize][col as usize] == '#'
                        }) {
                            total_squares += 1;
                        }
                    }
                }
            }
        }
    }

    if part == 1 {
        total_squares
    } else {
        total_squares / 8
    }
}

fn main() {
    println!("Part 1: {}", solve(1));
    println!("Part 2: {}", solve(2));
}
