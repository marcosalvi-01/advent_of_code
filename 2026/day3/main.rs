fn main() {
    let input_file = std::fs::read_to_string("input");
    // let input_file = std::fs::read_to_string("input.example");
    let input: String;
    match input_file {
        Ok(input_file) => input = input_file.trim().to_string(),
        Err(_) => panic!("error reading file"),
    }

    // println!("{input}");

    let grid = input
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    println!("not rotated {}", not_rotated(grid.clone()));

    println!("rotated {}", rotated(grid));
}

// I go through all cells, i find a tree (A in this case), then i check for all cells between [0..3][2..3] instead of [0..3][0..3], basically that is a subgrid so that i don't risk of finding the same square twice, i only look for the top left and then for the top right, then see if the other two exists. is that right?
// then when i am at the D cell for example i only check [2..3][1..3] so to avoid finding the same square twice. so we limit on the current row and next column subgrid
fn rotated(grid: Vec<Vec<char>>) -> i32 {
    let mut count = 0;
    let rows = grid.len();

    // the difference between B-A and then summed to B inverting i & j
    // .#...
    // ....# (1,4)
    // .....
    // #....
    // ...#. (4,3)
    for (i, row) in grid.iter().enumerate() {
        for (j, char) in row.iter().enumerate() {
            // if the current char is not a tree then there cannot be a square here
            if *char != '#' {
                continue;
            }

            // if at the last element continue
            if j >= rows - 1 || i >= rows - 1 {
                continue;
            }

            for k in i..rows {
                for g in j + 1..rows {
                    if k > rows {
                        continue;
                    }
                    if g > rows {
                        continue;
                    }
                    // top right
                    let i_tr = k;
                    let j_tr = g;
                    if grid[i_tr][j_tr] == '#' {
                        // bottom right
                        // i_tr is the row of the top right corner
                        // j_tr is the column of the top right corner
                        // the difference between B-A and then summed to B inverting i & j
                        let i_br = (j_tr - j) + i_tr;
                        if i_br >= rows {
                            continue;
                        }
                        if (i_tr - i) > j_tr {
                            continue;
                        }
                        let j_br = j_tr - (i_tr - i);
                        if grid[i_br][j_br] == '#' {
                            // bottom left
                            if (i_tr - i) > i_br {
                                continue;
                            }
                            let i_bl = i_br - (i_tr - i);
                            if (j_tr - j) > j_br {
                                continue;
                            }
                            let j_bl = j_br - (j_tr - j);
                            if grid[i_bl][j_bl] == '#' {
                                // all 4 corners are there so this is a square
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    return count;
}

// go through each cell, for each cell (that has a tree) check for all possible squares that use that cell as its
// top left corner. do this by checking based on the current column/row (whichever is the
// minimum), if there are all the necessary corners in a clockwise check
fn not_rotated(grid: Vec<Vec<char>>) -> i32 {
    let mut count = 0;
    let rows = grid.len();

    for (i, row) in grid.iter().enumerate() {
        for (j, char) in row.iter().enumerate() {
            // if the current char is not a tree then there cannot be a square here
            if *char != '#' {
                continue;
            }

            // if at the last element continue
            if j >= rows - 1 || i >= rows - 1 {
                continue;
            }

            // check if there is a tree in its next clockwise position
            for k in (1..(rows - j)).rev() {
                if k + i >= rows || k + j >= rows || k == 0 {
                    continue;
                }
                if grid[i][j + k] == '#' {
                    if grid[i + k][j + k] == '#' {
                        if grid[i + k][j] == '#' {
                            // all 4 corners are there so this is a square
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    return count;
}
