
use std::collections::{HashMap, VecDeque};
use std::fs;

type Graph = HashMap<usize, Vec<usize>>;

fn bfs(start: usize, graph: &Graph) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let distance = distances[&node];

        for &neighbor in &graph[&node] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, distance + 1);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn find_center(graph: &Graph) -> usize {
    graph
        .keys()
        .map(|&node| {
            let distances = bfs(node, graph);
            let total_distance: usize = distances.values().sum();

            (node, total_distance)
        })
        .min_by_key(|&(_, distance)| distance)
        .unwrap()
        .0
}

fn find_coordinates(
    distances: [usize; 3],
    anchors: [(i32, i32); 3],
) -> Vec<(i32, i32)> {
    let mut x_min = i32::MIN;
    let mut x_max = i32::MAX;
    let mut y_min = i32::MIN;
    let mut y_max = i32::MAX;

    for i in 0..3 {
        let (ax, ay) = anchors[i];
        let d = distances[i] as i32;

        x_min = x_min.max(ax - d);
        x_max = x_max.min(ax + d);
        y_min = y_min.max(ay - d);
        y_max = y_max.min(ay + d);
    }

    let mut candidates = Vec::new();

    for x in x_min..=x_max {
        for y in y_min..=y_max {
            let valid = (0..3).all(|i| {
                let (ax, ay) = anchors[i];

                (x - ax).abs() as usize
                    + (y - ay).abs() as usize
                    == distances[i]
            });

            if valid {
                candidates.push((x, y));
            }
        }
    }

    candidates
}

fn solve() -> (usize, Vec<(i32, i32)>) {
    let input = fs::read_to_string("6.txt").unwrap();

    let mut graph: Graph = HashMap::new();

    for line in input.lines() {
        let Some((node, neighbors)) = line.trim().split_once('-') else {
            continue;
        };

        let node: usize = node.parse().unwrap();

        graph.entry(node).or_default();

        for neighbor in neighbors.split(',') {
            let neighbor: usize = neighbor.parse().unwrap();

            graph.entry(node).or_default().push(neighbor);
            graph.entry(neighbor).or_default().push(node);
        }
    }

    let center = find_center(&graph);
    
    let from_1 = bfs(1, &graph);
    let from_2 = bfs(2, &graph);
    let from_3 = bfs(3, &graph);

    let target = 2026;

    let distances = [
        from_1[&target],
        from_2[&target],
        from_3[&target],
    ];

    let anchors = [
        (47, 30),
        (29, 59),
        (56, 35),
    ];

    let coordinates = find_coordinates(distances, anchors);

    (center, coordinates)
}

fn main() {
    let (part1, part2) = solve();

    println!("Part 1: {}", part1);
    println!("Part 2 candidates: {:?}", part2);
}
