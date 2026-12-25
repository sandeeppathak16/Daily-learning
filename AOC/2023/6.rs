use std::collections::HashMap;


fn winning_ways(time: i64, record: i64) -> i64 {
    let mut left = 0;
    let mut right = time / 2;

    while left < right {
        let mid = left + (right - left) / 2;

        if mid * (time - mid) > record {
            right = mid;
        } else {
            left = mid + 1;
        }
    }

    let first_winning = left;

    if first_winning * (time - first_winning) <= record {
        return 0;
    }

    time - 2 * first_winning + 1
}


fn main() {
    // part 1 input
    // let input: HashMap<i64, i64> = HashMap::from([
    //     (58, 434),
    //     (81, 1041),
    //     (96, 2219),
    //     (76, 1218)
    // ]);

    // part 2 input 
    let input: HashMap<i64, i64> = HashMap::from([
        (58819676, 434104122191218)
    ]);

    let mut ans: i64 = 1;

    for (time, max_distance) in &input {
        let winning_ways: i64 = winning_ways(*time, *max_distance);
        ans *= winning_ways;
    }

    println!("Part 1 answer: {}", ans);
}