use std::io;

fn insertion_sort(arr: &mut Vec<i32>) {
    let n = arr.len();

    for i in 1..n {
        let key = arr[i];
        let mut position = i;

        while position > 0 && arr[position - 1] > key {
            arr[position] = arr[position - 1];
            position -= 1;
        }

        arr[position] = key;
    }
}

fn main() {
    println!("Enter array elements separated by spaces:");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let mut arr: Vec<i32> = input
        .split_whitespace()
        .map(|x| x.parse::<i32>().expect("Invalid number"))
        .collect();

    println!("Sorting Input array: {:?}", arr);

    insertion_sort(&mut arr);

    println!("Array after sorting: {:?}", arr);
}