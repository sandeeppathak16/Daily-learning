use std::io;

fn counting_sort(arr: &mut [usize]) {
    if arr.is_empty() {
        return;
    }

    let max_value = *arr.iter().max().unwrap();

    let mut count = vec![0; max_value + 1];

    for &num in arr.iter() {
        count[num] += 1;
    }

    let mut index = 0;

    for num in 0..count.len() {
        for _ in 0..count[num] {
            arr[index] = num;
            index += 1;
        }
    }
}

fn main() {
    println!("Enter array elements separated by spaces:");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let mut arr: Vec<usize> = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().expect("Invalid number"))
        .collect();

    println!("Sorting Input array: {:?}", arr);

    counting_sort(&mut arr);

    println!("Array after sorting: {:?}", arr);
}
