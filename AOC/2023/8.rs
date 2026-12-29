use std::collections::HashMap;
use std::fs;

type Graph<'a> = HashMap<&'a str, (&'a str, &'a str)>;

fn parse_input(input: &str) -> (Vec<char>, Graph<'_>, Vec<&str>) {
    let (instructions, mappings) = input.split_once("\n\n").unwrap();

    let instructions: Vec<char> = instructions.trim().chars().collect();

    let mut graph = HashMap::new();
    let mut start_nodes = Vec::new();

    for line in mappings.lines() {
        let (key, value) = line.split_once("=").unwrap();
        let (left, right) = value.split_once(",").unwrap();

        let key = key.trim();
        let left = left.trim().trim_matches('(');
        let right = right.trim().trim_matches(')');

        graph.insert(key, (left, right));

        if key.ends_with('A') {
            start_nodes.push(key);
        }
    }

    (instructions, graph, start_nodes)
}

fn navigate<'a>(
    graph: &Graph<'a>,
    node: &'a str,
    direction: char,
) -> &'a str {
    let destination = graph.get(node).expect("Node not found");

    match direction {
        'R' => destination.1,
        'L' => destination.0,
        _ => panic!("Invalid instruction"),
    }
}

fn steps_until<'a, F>(
    graph: &Graph<'a>,
    instructions: &[char],
    mut nodes: Vec<&'a str>,
    condition: F,
) -> usize
where
    F: Fn(&[&str]) -> bool,
{
    let mut steps = 0;
    let mut i = 0;

    while !condition(&nodes) {
        let direction = instructions[i];

        nodes = nodes
            .iter()
            .map(|&node| navigate(graph, node, direction))
            .collect();

        i = (i + 1) % instructions.len();
        steps += 1;
    }

    steps
}

fn find_z_steps(
    graph: &Graph,
    instructions: &[char],
    start: &str,
) -> usize {
    let mut node = start;
    let mut steps = 0;
    let mut i = 0;

    loop {
        node = navigate(graph, node, instructions[i]);

        steps += 1;
        i = (i + 1) % instructions.len();

        if node.ends_with('Z') {
            return steps;
        }
    }
}


fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }

    a
}

fn lcm(a: usize, b: usize) -> usize {
    a / gcd(a, b) * b
}


fn main() {
    let input = fs::read_to_string("8.txt").unwrap();

    let (instructions, graph, start_nodes) = parse_input(&input);
    
    let ans1 = steps_until(
        &graph,
        &instructions,
        vec!["AAA"],
        |nodes| nodes[0] == "ZZZ",
    );

    println!("Part 1: {}", ans1);

    let z_steps: Vec<usize> = start_nodes
        .iter()
        .map(|&node| find_z_steps(&graph, &instructions, node))
        .collect();

    println!("Individual Z steps: {:?}", z_steps);

    let ans2 = z_steps
        .iter()
        .fold(1, |acc, &steps| lcm(acc, steps));

    println!("Part 2: {}", ans2);
}