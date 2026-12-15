use std::io;


fn selection_sort(arr: &mut Vec<i32>) {
    let n = arr.len();

    for i in 0..n {

        let mut min_index = i;

        for j in i + 1..n {
            if arr[j] < arr[min_index] {
                min_index = j;
            }
        }

        if min_index != i {
            arr.swap(i, min_index);
        }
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
    selection_sort(&mut arr);

    println!("Array after sorting {:?}", arr);

}