use std::fs;
// use std::collections::HashMap;

// fn main() {
//     let input = fs::read_to_string("5.txt").expect("unable to read file");

//     let input = input.replace("\r\n", "\n");

//     let sections: Vec<&str> = input.split("\n\n").filter(|s| !s.trim().is_empty()).collect();

//     let seeds: Vec<i64> = sections[0]
//         .split_once(":")
//         .unwrap()
//         .1
//         .split_whitespace()
//         .map(|x| x.parse::<i64>().unwrap())
//         .collect();

//     fn map(source: i64, destination: i64, lenth: i64) -> HashMap<i64, i64> {
//         let mut hashmap: HashMap<i64, i64> = HashMap::new();

//         for i in 0..lenth {
//             hashmap.insert(source + i, destination + i);
//         }

//         hashmap
//     }

//     let mut maps: HashMap<String, HashMap<i64, i64>> = HashMap::new();

//     for section in &sections[1..] {
//         let mut lines = section.lines();

//         let map_name = lines.next().unwrap().trim().to_string();

//         let mut current_map = HashMap::new();

//         for line in lines {
//             let values: Vec<i64> = line
//                 .split_whitespace()
//                 .map(|x| x.parse::<i64>().unwrap())
//                 .collect();

//             let destination = values[0];
//             let source = values[1];
//             let length = values[2];

//             current_map.extend(map(source, destination, length));
//         }

//         maps.insert(map_name, current_map);
//     }

//     let map_order = [
//         "seed-to-soil map:",
//         "soil-to-fertilizer map:",
//         "fertilizer-to-water map:",
//         "water-to-light map:",
//         "light-to-temperature map:",
//         "temperature-to-humidity map:",
//         "humidity-to-location map:",
//     ];

//     let mut locations = Vec::new();

//     for seed in seeds {
//         let mut value = seed;

//         for name in map_order {
//             if let Some(mapping) = maps.get(name) {
//                 value = *mapping.get(&value).unwrap_or(&value);
//             }
//         }

//         locations.push(value);
//     }

//     println!("Minimum location: {:?}", locations.iter().min());

// }


fn part1() {
    let input = fs::read_to_string("5.txt").unwrap();

    let sections: Vec<&str> = input.split("\n\n").collect();

    let seeds: Vec<i64> = sections[0]
        .split_once(':')
        .unwrap()
        .1
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let mut min_location = i64::MAX;

    for seed in seeds {
        let mut value = seed;

        for section in &sections[1..] {
            let mut lines = section.lines();
            lines.next();

            for line in lines {
                let values: Vec<i64> = line
                    .split_whitespace()
                    .map(|x| x.parse().unwrap())
                    .collect();

                let destination = values[0];
                let source = values[1];
                let length = values[2];

                if value >= source && value < source + length {
                    value = destination + (value - source);
                    break;
                }
            }
        }

        min_location = min_location.min(value);
    }

    println!("part 1 answer: {}", min_location);
}


fn part2() {
    let input = fs::read_to_string("5.txt").unwrap();
    let sections: Vec<&str> = input.split("\n\n").collect();

    let seeds: Vec<i64> = sections[0]
        .split_once(':')
        .unwrap()
        .1
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let mut ranges: Vec<(i64, i64)> = seeds
        .chunks_exact(2)
        .map(|p| (p[0], p[0] + p[1]))
        .collect();

    for section in &sections[1..] {
        let mut mappings = Vec::new();

        for line in section.lines().skip(1) {
            let v: Vec<i64> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();

            mappings.push((v[1], v[1] + v[2], v[0] - v[1]));
        }

        let mut new_ranges = Vec::new();

        for (start, end) in ranges {
            let mut pending = vec![(start, end)];

            for &(src_start, src_end, offset) in &mappings {
                let mut remaining = Vec::new();

                for (a, b) in pending {
                    let left = a.max(src_start);
                    let right = b.min(src_end);

                    if left < right {
                        new_ranges.push((
                            left + offset,
                            right + offset,
                        ));

                        if a < left {
                            remaining.push((a, left));
                        }

                        if right < b {
                            remaining.push((right, b));
                        }
                    } else {
                        remaining.push((a, b));
                    }
                }

                pending = remaining;

                if pending.is_empty() {
                    break;
                }
            }

            new_ranges.extend(pending);
        }

        ranges = new_ranges;
    }

    let answer = ranges.iter().map(|r| r.0).min().unwrap();

    println!("Part 2 answer: {}", answer);
}


fn main() {
    part1();
    part2();
}
