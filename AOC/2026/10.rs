
// use std::collections::{HashSet, VecDeque};
// use std::fs;

// fn solve(grid: &[Vec<char>], broadcast: bool) -> u128 {
//     let rows = grid.len();
//     let cols = grid[0].len();

//     let mut robots = Vec::new();
//     let mut shelters = HashSet::new();

//     for r in 0..rows {
//         for c in 0..cols {
//             match grid[r][c] {
//                 '@' => robots.push(r * cols + c),
//                 'S' => {
//                     shelters.insert(r * cols + c);
//                 }
//                 _ => {}
//             }
//         }
//     }

//     robots.sort_unstable();

//     assert_eq!(robots.len(), shelters.len());

//     let directions: [(isize, isize); 4] = [
//         (-1, 0),
//         (1, 0),
//         (0, -1),
//         (0, 1),
//     ];

//     let mut queue = VecDeque::new();
//     let mut visited = HashSet::new();

//     visited.insert(robots.clone());
//     queue.push_back((robots, 0u128));

//     while let Some((state, steps)) = queue.pop_front() {
//         if state.iter().all(|pos| shelters.contains(pos)) {
//             return steps;
//         }

//         let robot_count = state.len();

//         let move_count = if broadcast {
//             1
//         } else {
//             robot_count
//         };

//         for robot_index in 0..move_count {
//             for (dr, dc) in directions {
//                 let mut next_state = state.clone();

//                 let start = if broadcast {
//                     0
//                 } else {
//                     robot_index
//                 };

//                 let end = if broadcast {
//                     robot_count
//                 } else {
//                     robot_index + 1
//                 };

//                 for i in start..end {
//                     let pos = state[i];

//                     let r = pos / cols;
//                     let c = pos % cols;

//                     let nr = r as isize + dr;
//                     let nc = c as isize + dc;

//                     if nr < 0
//                         || nc < 0
//                         || nr >= rows as isize
//                         || nc >= cols as isize
//                     {
//                         continue;
//                     }

//                     let nr = nr as usize;
//                     let nc = nc as usize;

//                     if grid[nr][nc] != '#' {
//                         next_state[i] = nr * cols + nc;
//                     }
//                 }

//                 next_state.sort_unstable();

//                 if visited.insert(next_state.clone()) {
//                     queue.push_back((next_state, steps + 1));
//                 }
//             }
//         }
//     }

//     panic!("No solution found");
// }

// fn main() {
//     let input = fs::read_to_string("10.txt").unwrap();

//     let mut grids = Vec::new();
//     let mut current_grid = Vec::new();

//     for line in input.lines() {
//         if line.trim().is_empty() {
//             if !current_grid.is_empty() {
//                 grids.push(current_grid);
//                 current_grid = Vec::new();
//             }
//         } else {
//             current_grid.push(line.chars().collect::<Vec<char>>());
//         }
//     }

//     if !current_grid.is_empty() {
//         grids.push(current_grid);
//     }

//     let mut part1: u128 = 1;
//     let mut part2: u128 = 1;

//     for (i, grid) in grids.iter().enumerate() {
//         let first = solve(grid, false);
//         let second = solve(grid, true);

//         println!("Grid {}: Part 1 = {}, Part 2 = {}", i + 1, first, second);

//         part1 *= first;
//         part2 *= second;
//     }

//     println!("Part 1: {}", part1);
//     println!("Part 2: {}", part2);
// }


use std::collections::{HashSet, VecDeque};
use std::fs;
use std::hash::{BuildHasherDefault, Hasher};
use std::thread;

#[derive(Default)]
struct FastHasher(u64);

impl Hasher for FastHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }
    fn write_u128(&mut self, x: u128) {
        let mut h = (x as u64) ^ ((x >> 64) as u64).wrapping_mul(0x9E3779B97F4A7C15);
        h = (h ^ (h >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94D049BB133111EB);
        self.0 = h ^ (h >> 31);
    }
}

type FastSet = HashSet<u128, BuildHasherDefault<FastHasher>>;

struct Board {
    next: Vec<[usize; 4]>,
    shelter: Vec<bool>,
    robots: Vec<usize>,
}

impl Board {
    fn new(grid: &[Vec<char>]) -> Self {
        let rows = grid.len();
        let cols = grid[0].len();

        let mut id = vec![usize::MAX; rows * cols];
        let mut cells = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != '#' {
                    id[r * cols + c] = cells.len();
                    cells.push((r, c));
                }
            }
        }

        let mut next = Vec::with_capacity(cells.len());
        let mut shelter = Vec::with_capacity(cells.len());
        let mut robots = Vec::new();

        for (i, &(r, c)) in cells.iter().enumerate() {
            let step = |nr: usize, nc: usize| {
                if nr < rows && nc < cols && id[nr * cols + nc] != usize::MAX {
                    id[nr * cols + nc]
                } else {
                    i
                }
            };
            next.push([
                step(r.wrapping_sub(1), c),
                step(r + 1, c),
                step(r, c.wrapping_sub(1)),
                step(r, c + 1),
            ]);
            shelter.push(grid[r][c] == 'S');
            if grid[r][c] == '@' {
                robots.push(i);
            }
        }

        assert_eq!(robots.len(), shelter.iter().filter(|&&s| s).count());
        Board { next, shelter, robots }
    }

    fn independent(&self) -> u128 {
        let mut dist = vec![u32::MAX; self.next.len()];
        let mut queue = VecDeque::new();

        for (i, &s) in self.shelter.iter().enumerate() {
            if s {
                dist[i] = 0;
                queue.push_back(i);
            }
        }

        while let Some(p) = queue.pop_front() {
            for &q in &self.next[p] {
                if dist[q] == u32::MAX {
                    dist[q] = dist[p] + 1;
                    queue.push_back(q);
                }
            }
        }

        self.robots
            .iter()
            .map(|&r| {
                assert!(dist[r] != u32::MAX, "No solution found");
                dist[r] as u128
            })
            .sum()
    }

    fn broadcast(&self) -> u128 {
        if self.robots.iter().all(|&p| self.shelter[p]) {
            return 0;
        }

        let bits = usize::BITS - self.next.len().leading_zeros();
        let max = (128 / bits) as usize;
        assert!(self.robots.len() <= max, "Too many robots to pack into u128");
        let mask = (1u128 << bits) - 1;

        let pack = |cells: &[usize]| {
            cells.iter().fold(0u128, |k, &p| (k << bits) | (p as u128 + 1))
        };

        let mut start = self.robots.clone();
        start.sort_unstable();
        start.dedup();

        let first = pack(&start);
        let mut visited = FastSet::default();
        visited.insert(first);

        let mut frontier = vec![first];
        let mut upcoming = Vec::new();
        let mut steps = 0u128;
        let mut current = [0usize; 128];
        let mut moved = [0usize; 128];

        while !frontier.is_empty() {
            steps += 1;
            for &state in &frontier {
                let mut key = state;
                let mut n = 0;
                while key != 0 {
                    current[n] = (key & mask) as usize - 1;
                    key >>= bits;
                    n += 1;
                }

                for d in 0..4 {
                    let mut len = 0;
                    let mut solved = true;
                    for &p in &current[..n] {
                        let q = self.next[p][d];
                        let mut j = len;
                        while j > 0 && moved[j - 1] > q {
                            j -= 1;
                        }
                        if j > 0 && moved[j - 1] == q {
                            continue;
                        }
                        moved.copy_within(j..len, j + 1);
                        moved[j] = q;
                        len += 1;
                        solved &= self.shelter[q];
                    }

                    if solved {
                        return steps;
                    }

                    let k = pack(&moved[..len]);
                    if visited.insert(k) {
                        upcoming.push(k);
                    }
                }
            }
            frontier.clear();
            std::mem::swap(&mut frontier, &mut upcoming);
        }

        panic!("No solution found");
    }
}

fn main() {
    let input = fs::read_to_string("10.txt").expect("cannot read 10.txt");

    let mut grids: Vec<Vec<Vec<char>>> = vec![Vec::new()];
    for line in input.lines() {
        if line.trim().is_empty() {
            if !grids.last().unwrap().is_empty() {
                grids.push(Vec::new());
            }
        } else {
            grids.last_mut().unwrap().push(line.chars().collect());
        }
    }
    grids.retain(|g| !g.is_empty());

    let results: Vec<(u128, u128)> = thread::scope(|s| {
        let handles: Vec<_> = grids
            .iter()
            .map(|g| {
                s.spawn(move || {
                    let board = Board::new(g);
                    (board.independent(), board.broadcast())
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });

    let (mut part1, mut part2) = (1u128, 1u128);
    for (i, &(a, b)) in results.iter().enumerate() {
        println!("Grid {}: Part 1 = {}, Part 2 = {}", i + 1, a, b);
        part1 *= a;
        part2 *= b;
    }
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}