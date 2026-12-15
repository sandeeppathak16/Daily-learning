use std::io;


fn buble_sort(arr: &mut Vec<i32>) {
    let n = arr.len();

    for i in 0..n {
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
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
    buble_sort(&mut arr);

    println!("Array after sorting {:?}", arr);

}