
fn get_char(seed: &[u8], position: u128) -> u8 {
    let seed_length = seed.len() as u128;

    let mut length = seed_length;
    let mut step = 1u128;
    let mut position = position;

    while length <= position {
        length += step;
        step += 1;
    }

    while position >= seed_length {
        let old_length = length - (step - 1);

        if position >= old_length {
            let offset = position - old_length;
            position = 2 * (step - 1) - 2 - offset;
        }

        length = old_length;
        step -= 1;
    }

    seed[position as usize]
}

fn solve(seed: &str, start: u128, password_length: usize) -> String {
    let seed = seed.as_bytes();

    (start - 1..start - 1 + password_length as u128)
        .map(|position| get_char(seed, position) as char)
        .collect()
}

fn main() {
    let seed = "qsjdpkmv";
    let original_start = 1457;
    let length = 16;

    let start = 100_000_000_000_000u128 + original_start;

    println!("Password: {}", solve(seed, start, length));

    println!("Example: {}", solve("abcde", 100_000_000_000_060, 8));
}
