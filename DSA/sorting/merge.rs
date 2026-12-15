use std::io;

fn merge(arr: &mut Vec<i32>, left: usize, mid: usize, right: usize) {
    let mut left_part: Vec<i32> = Vec::new();
    let mut right_part: Vec<i32> = Vec::new();

    for i in left..mid + 1 {
        left_part.push(arr[i]);
    }

    for i in mid + 1..right + 1 {
        right_part.push(arr[i]);
    }

    let mut left_index = 0;
    let mut right_index = 0;
    let mut write_index = left;

    while left_index < left_part.len() && right_index < right_part.len() {
        if left_part[left_index] <= right_part[right_index] {
            arr[write_index] = left_part[left_index];
            left_index += 1;
        } else {
            arr[write_index] = right_part[right_index];
            right_index += 1;
        }

        write_index += 1;
    }

    while left_index < left_part.len() {
        arr[write_index] = left_part[left_index];
        left_index += 1;
        write_index += 1
    }

    while right_index < right_part.len() {
        arr[write_index] = right_part[right_index];
        right_index += 1;
        write_index += 1;
    }
}


fn merge_sort(arr: &mut Vec<i32>, left: usize, right: usize) {
   if left >= right {
        return
   }

   let mid = left + (right - left) / 2 ;

   merge_sort(arr, left, mid);
   merge_sort(arr, mid + 1, right);

   merge(arr, left, mid, right)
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

    let n = arr.len();

    if n > 0 {
        merge_sort(&mut arr, 0, n - 1);
    }

    println!("Array after sorting: {:?}", arr);
}