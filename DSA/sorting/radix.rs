use std::io;


fn counting_sort_by_digit(arr: &mut [usize], exp: usize) {
    let n = arr.len();
    let mut output = vec![0; n];
    let mut count = [0; 10];

    for &num in arr.iter() {
        let digit = (num / exp) % 10;
        count[digit] += 1;
    }

    for i in 1..10 {
        count[i] += count[i - 1];
    }

    for i in (0..n).rev() {
        let digit = (arr[i] / exp) % 10;

        count[digit] -= 1;
        output[count[digit]] = arr[i];
    }

    arr.copy_from_slice(&output);
}

fn radix_sort(arr: &mut [usize]) {
    if arr.is_empty() {
        return;
    }

    let max_value = *arr.iter().max().unwrap();

    let mut exp = 1;

    while max_value / exp > 0 {
        counting_sort_by_digit(arr, exp);

        if exp > max_value / 10 {
            break;
        }

        exp *= 10;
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

    radix_sort(&mut arr);

    println!("Array after sorting: {:?}", arr);
}
