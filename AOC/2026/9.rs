
use std::collections::VecDeque;
use std::fs;

const SHAPES: [u8; 6] = [
    0b0011, // |
    0b1100, // -
    0b1010, // F
    0b0110, // 7
    0b1001, // L
    0b0101, // J
];

const SYMBOLS: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];
const ALL_SHAPES: u8 = 0b111111;

const DIRECTIONS: [(isize, isize, u8, u8); 4] = [
    (-1, 0, 1, 2),
    (1, 0, 2, 1),
    (0, -1, 4, 8),
    (0, 1, 8, 4),
];

fn cost(tile: char, r: usize, c: usize) -> u128 {
    let base = match tile {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => return 0,
    };

    base * (1 + r as u128 + 1000 * c as u128)
}

fn propagate(
    grid: &[Vec<char>],
    domains: &mut [u8],
    rows: usize,
    cols: usize,
) -> bool {
    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                let i = r * cols + c;

                if domains[i] == 0 {
                    continue;
                }

                for &(dr, dc, direction, opposite) in &DIRECTIONS {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;

                    let inside =
                        nr >= 0
                            && nr < rows as isize
                            && nc >= 0
                            && nc < cols as isize;

                    let neighbor_domain = if inside {
                        let j = nr as usize * cols + nc as usize;

                        if grid[nr as usize][nc as usize] == '#' {
                            0
                        } else {
                            domains[j]
                        }
                    } else {
                        0
                    };

                    let mut new_domain = 0u8;

                    for a in 0..6 {
                        if domains[i] & (1 << a) == 0 {
                            continue;
                        }

                        let connects = SHAPES[a] & direction != 0;

                        if neighbor_domain == 0 {
                            if !connects {
                                new_domain |= 1 << a;
                            }
                            continue;
                        }

                        for b in 0..6 {
                            if neighbor_domain & (1 << b) == 0 {
                                continue;
                            }

                            let neighbor_connects =
                                SHAPES[b] & opposite != 0;

                            if connects == neighbor_connects {
                                new_domain |= 1 << a;
                                break;
                            }
                        }
                    }

                    if new_domain == 0 {
                        return false;
                    }

                    if new_domain != domains[i] {
                        domains[i] = new_domain;
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            return true;
        }
    }
}

fn connected_possible(
    domains: &[u8],
    rows: usize,
    cols: usize,
) -> bool {
    let total = domains.iter().filter(|&&d| d != 0).count();

    if total == 0 {
        return false;
    }

    let mut possible = vec![Vec::new(); domains.len()];
    let mut forced = vec![Vec::new(); domains.len()];

    for r in 0..rows {
        for c in 0..cols {
            let i = r * cols + c;

            if domains[i] == 0 {
                continue;
            }

            for d in [1usize, 3usize] {
                let (dr, dc, direction, opposite) = DIRECTIONS[d];

                let nr = r as isize + dr;
                let nc = c as isize + dc;

                if nr < 0
                    || nr >= rows as isize
                    || nc < 0
                    || nc >= cols as isize
                {
                    continue;
                }

                let j = nr as usize * cols + nc as usize;

                if domains[j] == 0 {
                    continue;
                }

                let mut can_connect = false;
                let mut can_disconnect = false;

                for a in 0..6 {
                    if domains[i] & (1 << a) == 0 {
                        continue;
                    }

                    for b in 0..6 {
                        if domains[j] & (1 << b) == 0 {
                            continue;
                        }

                        let connects_a = SHAPES[a] & direction != 0;
                        let connects_b = SHAPES[b] & opposite != 0;

                        if connects_a != connects_b {
                            continue;
                        }

                        if connects_a {
                            can_connect = true;
                        } else {
                            can_disconnect = true;
                        }
                    }
                }

                if can_connect {
                    possible[i].push(j);
                    possible[j].push(i);
                }

                if can_connect && !can_disconnect {
                    forced[i].push(j);
                    forced[j].push(i);
                }
            }
        }
    }

    let start = domains.iter().position(|&d| d != 0).unwrap();

    let mut visited = vec![false; domains.len()];
    let mut queue = VecDeque::new();

    visited[start] = true;
    queue.push_back(start);

    let mut reached = 0;

    while let Some(node) = queue.pop_front() {
        reached += 1;

        for &next in &possible[node] {
            if !visited[next] {
                visited[next] = true;
                queue.push_back(next);
            }
        }
    }

    if reached != total {
        return false;
    }

    let mut visited = vec![false; domains.len()];

    for i in 0..domains.len() {
        if domains[i] == 0 || visited[i] {
            continue;
        }

        let mut queue = VecDeque::new();
        queue.push_back(i);
        visited[i] = true;

        let mut vertices = 0;
        let mut edges = 0;

        while let Some(node) = queue.pop_front() {
            vertices += 1;
            edges += forced[node].len();

            for &next in &forced[node] {
                if !visited[next] {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }

        edges /= 2;

        if edges >= vertices && vertices < total {
            return false;
        }
    }

    true
}

fn search(
    grid: &[Vec<char>],
    mut domains: Vec<u8>,
    rows: usize,
    cols: usize,
) -> Option<Vec<u8>> {
    if !propagate(grid, &mut domains, rows, cols) {
        return None;
    }

    if !connected_possible(&domains, rows, cols) {
        return None;
    }

    let mut best_index = None;
    let mut best_count = 7;

    for (i, &domain) in domains.iter().enumerate() {
        let count = domain.count_ones();

        if count > 1 && count < best_count {
            best_count = count;
            best_index = Some(i);
        }
    }

    let Some(index) = best_index else {
        return Some(domains);
    };

    for shape in 0..6 {
        if domains[index] & (1 << shape) == 0 {
            continue;
        }

        let mut next = domains.clone();
        next[index] = 1 << shape;

        if let Some(solution) = search(grid, next, rows, cols) {
            return Some(solution);
        }
    }

    None
}

fn calculate_cost(domains: &[u8], rows: usize, cols: usize) -> u128 {
    let mut total = 0;

    for r in 0..rows {
        for c in 0..cols {
            let domain = domains[r * cols + c];

            if domain.count_ones() != 1 {
                continue;
            }

            let index = domain.trailing_zeros() as usize;
            total += cost(SYMBOLS[index], r, c);
        }
    }

    total
}

fn solve(grid: Vec<Vec<char>>) -> (u128, u128) {
    let rows = grid.len();
    let cols = grid[0].len();

    assert!(grid.iter().all(|row| row.len() == cols));

    let mut initial_domains = Vec::new();

    for row in &grid {
        for &tile in row {
            let domain = match tile {
                '#' => 0,
                '.' => ALL_SHAPES,
                other => {
                    let index = SYMBOLS
                        .iter()
                        .position(|&shape| shape == other)
                        .expect("Invalid tile");

                    1 << index
                }
            };

            initial_domains.push(domain);
        }
    }

    let mut part1_domains = initial_domains.clone();

    assert!(propagate(
        &grid,
        &mut part1_domains,
        rows,
        cols
    ));

    let part1 = calculate_cost(&part1_domains, rows, cols);

    let part2_domains = search(
        &grid,
        initial_domains,
        rows,
        cols,
    )
    .expect("No valid single-loop solution found");

    let part2 = calculate_cost(&part2_domains, rows, cols);
    
    (part1, part2)
}

fn main() {
    let input = fs::read_to_string("9.txt").unwrap();

    let grid: Vec<Vec<char>> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    let (part1, part2) = solve(grid);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
