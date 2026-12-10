use std::{collections::HashMap, fs};

pub fn day01() {
    let file_path = "inputs/input01.txt";

    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let mut dict: HashMap<&str, u16> = HashMap::new();
    contents.lines().for_each(|l| {
        let id = dict.entry(l).or_insert(0);
        *id += 1;
    });

    println!("New dict {dict:#?}");

    let mut sorted: Vec<_> = dict.iter().collect();
    sorted.sort_by_key(|k| k.1);

    let sorted_inverse = sorted.clone();

    sorted.reverse();

    let mut result_most_common = 1;
    let mut result_least_common = 1;

    for i in 0..3 {
        result_most_common = result_most_common * sorted[i].0.parse::<i32>().unwrap();
        result_least_common = result_least_common * sorted_inverse[i].0.parse::<i32>().unwrap();
    }

    println!("\n Result most common: {}", result_most_common);
    println!("\n Result least common: {}", result_least_common);
}
