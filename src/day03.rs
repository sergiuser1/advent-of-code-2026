use std::fs;

pub fn day03() {
    let file_path = "inputs/input03.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let contents_lines = contents.trim().lines();
    let square_size = contents.trim().lines().count();

    let tree_char = '#';
    let mut number_of_squares = 0;

    println!("Square of size {}", square_size);

    let mut grid = vec![vec![false; square_size]; square_size];

    for (i, x) in contents_lines.enumerate() {
        for (j, y) in x.chars().enumerate() {
            {
                if y == tree_char {
                    grid[i][j] = true;
                }
            }
        }
    }

    let mut current_square_size;
    let mut j2;
    let mut left_corner;
    let mut right_corner;
    let mut bottom_row;

    for (i, x) in grid.iter().enumerate() {
        for (j, _) in x.iter().enumerate() {
            if grid[i][j] && j < square_size - 1 {
                j2 = j + 1;
                while j2 < square_size {
                    if grid[i][j2] {
                        current_square_size = j2 - j;
                        left_corner = j2;
                        right_corner = j2 + current_square_size;
                        bottom_row = i + current_square_size;

                        println!(
                            "i: {}, j2: {}, j: {}, current square size: {}",
                            i, j2, j, current_square_size
                        );

                        if bottom_row > current_square_size {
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
