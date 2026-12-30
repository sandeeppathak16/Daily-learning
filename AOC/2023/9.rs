use std::fs;

fn main() {
    let input = fs::read_to_string("9.txt").unwrap();

    let parse_input: Vec<Vec<i64>> = input
        .lines()
        .map(
            |line| 
            line.split_whitespace().map(|x| x.parse().unwrap()).collect()
        )
        .collect();

    let mut ans1: i64 = 0;
    let mut ans2: i64 = 0;

    for line in &parse_input {
        let mut nums: Vec<i64> = line.clone();


        let mut final_nums: Vec<i64> = Vec::new();
        let mut first_nums: Vec<i64> = Vec::new();
        
        while !nums.iter().all(|&x| x == 0) {
            final_nums.push(*nums.last().unwrap());
            first_nums.push(*nums.first().unwrap());

            nums = nums.windows(2)
                .map(|pair| pair[1] - pair[0])
                .collect::<Vec<i64>>();
        }

        ans1 += final_nums.into_iter().sum::<i64>();

        let total: i64 = first_nums
            .iter()
            .enumerate()
            .map(|(i, &num)| if i % 2 == 0 { num } else { -num })
            .sum();

        ans2 += total;
    }

    println!("part 1 answer: {}", ans1);
    println!("part 2 answer: {}", ans2);
}