use std::io;

fn partition_array(arr: &mut [i32], left: usize, right: usize) -> usize {
    let pivot = arr[right];
    let mut small_index = left;

    for i in left..right {
        if arr[i] <= pivot {
            arr.swap(small_index, i);
            small_index += 1;
        }
    }

    arr.swap(small_index, right);

    small_index
}

fn quick_sort(arr: &mut [i32], left: usize, right: usize) {
    if left >= right {
        return;
    }

    let pivot = partition_array(arr, left, right);

    if pivot > left {
        quick_sort(arr, left, pivot - 1);
    }

    if pivot < right {
        quick_sort(arr, pivot + 1, right);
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

    println!("Input array: {:?}", arr);

    let n = arr.len();

    if n > 0 {
        quick_sort(&mut arr, 0, n - 1);
    }

    println!("Array after sorting: {:?}", arr);
}