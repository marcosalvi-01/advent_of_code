use std::collections::HashMap;

fn main() {
    let input_file = std::fs::read_to_string("input");
    let input: String;
    match input_file {
        Ok(input_file) => input = input_file.trim().to_string(),
        Err(_) => panic!("error reading file"),
    }

    let program_str = "roygbv"; // in order of distrance is "rvobyg"

    let mut program: HashMap<char, i32> = HashMap::new();

    for (i, char) in program_str.chars().enumerate() {
        program.insert(
            char,
            i32::try_from(i).expect("error converting index to i32"),
        );
    }

    // --- part 2 ---
    let program_sorted = "rvbgyo";
    // take the string, make it into a map with each letter and the counts for each, then place them
    // using the order in the sorted program

    let mut counts: Vec<(char, i32)> = program_sorted.chars().map(|ch| (ch, 0)).collect();
    for char in input.chars() {
        let index = program_sorted
            .chars()
            .position(|ch| ch == char)
            .expect("unexpected character");

        counts[index].1 += 1;
    }

    let mut result_string: String = String::new();

    for (k, v) in counts {
        let repeat = usize::try_from(v).expect("position must be non-negative");
        result_string.push_str(&k.to_string().repeat(repeat));
    }

    println!("string: {result_string}");

    println!("distance: {}", calculate_distance(&result_string, &program))
}

fn calculate_distance(input: &str, program: &HashMap<char, i32>) -> i32 {
    let mut distance = 0;
    for char in input.chars() {
        // let position = distance % 6;
        match program.get(&char) {
            Some(index) => {
                let mut increment = index - (distance % 6);
                if increment <= 0 {
                    increment += 6
                }
                distance = distance + increment;

                // println!(
                //     "roygbv|roygbv|roygbv|roygbv|roygb     char={char}, distance={distance}, distance%6={position}, index={index}"
                // );
                // let spaces = usize::try_from(distance).expect("position must be non-negative");
                // println!("{}^", " ".repeat(spaces));
            }
            None => panic!("unexpected char: {char}"),
        };
    }
    return distance;
}
