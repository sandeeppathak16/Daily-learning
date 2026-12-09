
use std::collections::HashMap;
use std::fs;

#[derive(Debug)]
enum Instruction {
    Absolute(String, i64, i64),
    Relative(String, String, i64, i64),
    Between(String, String, String),
}

const EPS: f64 = 1e-9;

fn solve_system(
    instructions: &[Instruction],
    target: &str,
) -> (i64, i64) {
    let mut indices: HashMap<String, usize> = HashMap::new();

    let get_index = |name: &str, indices: &mut HashMap<String, usize>| {
        let next = indices.len();
        *indices.entry(name.to_string()).or_insert(next)
    };

    for instruction in instructions {
        match instruction {
            Instruction::Absolute(name, _, _) => {
                get_index(name, &mut indices);
            }
            Instruction::Relative(name, parent, _, _) => {
                get_index(name, &mut indices);
                get_index(parent, &mut indices);
            }
            Instruction::Between(name, first, second) => {
                get_index(name, &mut indices);
                get_index(first, &mut indices);
                get_index(second, &mut indices);
            }
        }
    }

    let n = indices.len();
    let target_index = *indices
        .get(target)
        .unwrap_or_else(|| panic!("Unknown location: {}", target));

    let mut matrix: Vec<Vec<f64>> = Vec::new();

    for instruction in instructions {
        let mut row = vec![0.0; n + 2];

        match instruction {
            Instruction::Absolute(name, x, y) => {
                let i = indices[name];
                row[i] = 1.0;
                row[n] = *x as f64;
                row[n + 1] = *y as f64;
            }

            Instruction::Relative(name, parent, dx, dy) => {
                let i = indices[name];
                let j = indices[parent];

                row[i] = 1.0;
                row[j] -= 1.0;

                row[n] = *dx as f64;
                row[n + 1] = *dy as f64;
            }

            Instruction::Between(name, first, second) => {
                let i = indices[name];
                let j = indices[first];
                let k = indices[second];

                row[i] += 2.0;
                row[j] -= 1.0;
                row[k] -= 1.0;
            }
        }

        matrix.push(row);
    }

    let m = matrix.len();
    let mut pivot_columns = Vec::new();
    let mut pivot_row = 0;

    for col in 0..n {
        if pivot_row >= m {
            break;
        }

        let best = (pivot_row..m)
            .max_by(|&a, &b| {
                matrix[a][col]
                    .abs()
                    .total_cmp(&matrix[b][col].abs())
            })
            .unwrap();

        if matrix[best][col].abs() < EPS {
            continue;
        }

        matrix.swap(pivot_row, best);

        let divisor = matrix[pivot_row][col];

        for j in col..n + 2 {
            matrix[pivot_row][j] /= divisor;
        }

        for r in 0..m {
            if r == pivot_row {
                continue;
            }

            let factor = matrix[r][col];

            if factor.abs() < EPS {
                continue;
            }

            for j in col..n + 2 {
                matrix[r][j] -= factor * matrix[pivot_row][j];
            }
        }

        pivot_columns.push(col);
        pivot_row += 1;
    }

    for row in &matrix {
        let all_zero = row[..n].iter().all(|v| v.abs() < EPS);

        if all_zero
            && (row[n].abs() > EPS || row[n + 1].abs() > EPS)
        {
            panic!("The input contains contradictory equations");
        }
    }

    let pivot_position = pivot_columns
        .iter()
        .position(|&col| col == target_index)
        .expect("Target coordinate is not uniquely determined");

    let row = &matrix[pivot_position];

    let pivot_set: std::collections::HashSet<usize> =
        pivot_columns.iter().copied().collect();

    for col in 0..n {
        if !pivot_set.contains(&col) && row[col].abs() > EPS {
            panic!(
                "Target {} depends on an unresolved variable",
                target
            );
        }
    }

    let x = row[n];
    let y = row[n + 1];

    assert!((x - x.round()).abs() < 1e-6, "Non-integer X coordinate");
    assert!((y - y.round()).abs() < 1e-6, "Non-integer Y coordinate");

    (x.round() as i64, y.round() as i64)
}

fn main() {
    let input = fs::read_to_string("7.txt").unwrap();

    let mut instructions = Vec::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() == 4 && parts[1] == "is" && parts[2] == "at" {
            let (x, y) = parts[3].split_once(',').unwrap();

            instructions.push(Instruction::Absolute(
                parts[0].to_string(),
                x.parse().unwrap(),
                y.parse().unwrap(),
            ));
        } else if parts.len() == 5
            && parts[1] == "is"
            && parts[3] == "from"
        {
            let (dx, dy) = parts[2].split_once(',').unwrap();

            instructions.push(Instruction::Relative(
                parts[0].to_string(),
                parts[4].to_string(),
                dx.parse().unwrap(),
                dy.parse().unwrap(),
            ));
        } else if parts.len() == 6
            && parts[1] == "is"
            && parts[2] == "between"
        {
            instructions.push(Instruction::Between(
                parts[0].to_string(),
                parts[3].to_string(),
                parts[5].to_string(),
            ));
        } else {
            panic!("Unrecognized instruction: {}", line);
        }
    }

    println!("Instructions: {}", instructions.len());

    let shovel = solve_system(&instructions, "SHOVEL");
    let x = solve_system(&instructions, "X");

    println!("Part 1 - SHOVEL: {},{}", shovel.0, shovel.1);
    println!("Part 2 - X: {},{}", x.0, x.1);
}
