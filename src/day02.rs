use std::{collections::HashMap, fs};

pub fn day02() {
    let file_path = "inputs/input02.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let mut contents_vec: Vec<char> = Vec::new();
    contents.trim().chars().for_each(|l| contents_vec.push(l));

    #[rustfmt::skip]
    let colors_hashmap = HashMap::from(
        [
            ('r', 0),
            ('o', 1),
            ('y', 2),
            ('g', 3),
            ('b', 4),
            ('v', 5)
        ]
    );

    let mut travel_distance = 0;
    let mut distance: i32 = -1;

    let mut temp_number_curr: i32 = -1;
    let mut temp_number_prev: i32 = -1;
    let mut char_prev = 'r';

    contents_vec.iter().for_each(|c| {
        temp_number_curr = colors_hashmap[c];
        temp_number_prev = colors_hashmap[&char_prev];

        distance = temp_number_prev - temp_number_curr;
        if distance < 0 {
            distance = -distance;
        } else {
            distance = 6 - distance;
        }
        travel_distance += distance;

        println!("{} -> {}, distance {}", char_prev, c, distance);

        char_prev = c.clone();
    });

    println!("Total distance: {}", travel_distance)
}

pub fn day02part2() {
    let file_path = "inputs/input02.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let mut contents_vec: Vec<char> = Vec::new();
    contents.trim().chars().for_each(|l| contents_vec.push(l));

    #[rustfmt::skip]
    let colors_hashmap_ranking = HashMap::from(
        [
            ('r', 0),
            ('o', 5),
            ('y', 4),
            ('g', 3),
            ('b', 2),
            ('v', 1)
        ]
    );

    let mut temp_number_a: i32 = -1;
    let mut temp_number_b: i32 = -1;

    contents_vec.sort_by(|a, b| {
        temp_number_a = colors_hashmap_ranking[a];
        temp_number_b = colors_hashmap_ranking[b];

        // println!("{} -> {}, distance {}", char_prev, c, distance);

        return temp_number_a.cmp(&temp_number_b);
    });

    println!("{:#?}", contents_vec);

    #[rustfmt::skip]
    let colors_hashmap = HashMap::from(
        [
            ('r', 0),
            ('o', 1),
            ('y', 2),
            ('g', 3),
            ('b', 4),
            ('v', 5)
        ]
    );

    let mut travel_distance = 0;
    let mut distance: i32 = -1;

    let mut temp_number_curr: i32 = -1;
    let mut temp_number_prev: i32 = -1;
    let mut char_prev = 'r';

    contents_vec.iter().for_each(|c| {
        temp_number_curr = colors_hashmap[c];
        temp_number_prev = colors_hashmap[&char_prev];

        distance = temp_number_prev - temp_number_curr;
        if distance < 0 {
            distance = -distance;
        } else {
            distance = 6 - distance;
        }
        travel_distance += distance;

        println!("{} -> {}, distance {}", char_prev, c, distance);

        char_prev = c.clone();
    });

    println!("Total distance: {}", travel_distance)
}
