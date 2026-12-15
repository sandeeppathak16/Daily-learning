use std::io;


fn bucket_sort(arr: &mut [f64]) {
    let n = arr.len();

    if n <= 1 {
        return;
    }

    let min_value = arr.iter().copied()
        .fold(f64::INFINITY, f64::min);

    let max_value = arr.iter().copied()
        .fold(f64::NEG_INFINITY, f64::max);

    if min_value == max_value {
        return;
    }

    let mut buckets: Vec<Vec<f64>> = vec![Vec::new(); n];

    for &num in arr.iter() {
        let bucket_index =
            (((num - min_value) / (max_value - min_value))
                * (n - 1) as f64) as usize;

        buckets[bucket_index].push(num);
    }

    let mut index = 0;

    for bucket in buckets.iter_mut() {
        bucket.sort_by(|a, b| a.partial_cmp(b).unwrap());

        for &num in bucket.iter() {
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

    let mut arr: Vec<f64> = input
        .split_whitespace()
        .map(|x| x.parse::<f64>().expect("Invalid number"))
        .collect();

    println!("Sorting Input array: {:?}", arr);

    bucket_sort(&mut arr);

    println!("Array after sorting: {:?}", arr);
}
