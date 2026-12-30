use std::fs;

pub fn day03() {
    let mut number_of_squares = 0;

    let (grid, max_square_size) = load_data();

    println!("Square of size {}", max_square_size);

    let mut current_square_size;
    let mut j2;
    let mut bottom_row;

    for (i, x) in grid.iter().enumerate() {
        for (j, _) in x.iter().enumerate() {
            if grid[i][j] && j < max_square_size - 1 {
                j2 = j + 1;
                while j2 < max_square_size {
                    if grid[i][j2] {
                        current_square_size = j2 - j;
                        bottom_row = i + current_square_size;

                        println!(
                            "i: {}, j2: {}, j: {}, btm row: {}, current square size: {}",
                            i, j2, j, bottom_row, current_square_size
                        );

                        if bottom_row >= max_square_size {
                            j2 += 1;
                            continue;
                        }

                        if grid[bottom_row][j] && grid[bottom_row][j2] {
                            println!(
                                "Found square at ({},{}), square size: {}",
                                i, j, current_square_size
                            );

                            number_of_squares += 1;
                        }
                    }
                    j2 += 1;
                }
            }
        }
    }

    println!("Number of squares {}", number_of_squares);
}

pub fn day03part02() {
    let mut number_of_squares = 0;

    let (grid, max_square_size) = load_data();

    let mut current_square_size;
    let mut j2;
    let mut bottom_row;

    let mut offset;

    for (i, x) in grid.iter().enumerate() {
        for (j, _) in x.iter().enumerate() {
            current_square_size = 1;
            if grid[i][j] && j < max_square_size - 1 {
                while current_square_size < max_square_size {
                    j2 = j + current_square_size;

                    // Over bounds
                    println!(
                        "i: {}, j2: {}, j: {}, current square size: {}",
                        i, j2, j, current_square_size
                    );
                    if j2 >= max_square_size {
                        offset = j2 - current_square_size;
                        j2 = max_square_size - 1
                    } else {
                        offset = 0;
                    }

                    println!("Checking top right corner ({},{})", i + offset, j2);
                    if i + offset >= max_square_size {
                        current_square_size += 1;
                        continue;
                    }

                    if grid[i + offset][j2] {
                        bottom_row = i + current_square_size;

                        // println!(
                        //     "i: {}, j2: {}, j: {}, btm row: {}, current square size: {}, offset: {}",
                        //     i, j2, j, bottom_row, current_square_size, offset
                        // );

                        if bottom_row >= max_square_size {
                            current_square_size += 1;
                            continue;
                        }

                        if grid[bottom_row - offset][j - offset] && grid[bottom_row][j2 - offset] {
                            println!(
                                "Found square at ({},{}), square size: {}",
                                i, j, current_square_size
                            );

                            number_of_squares += 1;
                        }
                    }

                    current_square_size += 1;
                }
                println!();
            }
        }
    }

    println!("Number of squares {}", number_of_squares);
}

fn load_data() -> (Vec<Vec<bool>>, usize) {
    let file_path = "inputs/input03.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let contents_lines = contents.trim().lines();
    let max_square_size = contents.trim().lines().count();

    let tree_char = '#';

    println!("Square of size {}", max_square_size);

    let mut grid = vec![vec![false; max_square_size]; max_square_size];

    for (i, x) in contents_lines.enumerate() {
        for (j, y) in x.chars().enumerate() {
            {
                if y == tree_char {
                    grid[i][j] = true;
                }
            }
        }
    }

    (grid, max_square_size)
}
