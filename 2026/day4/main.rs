use std::collections::{HashMap, HashSet};

fn main() {
    let input_file = std::fs::read_to_string("input");
    // let input_file = std::fs::read_to_string("input.example");
    let input: String;
    match input_file {
        Ok(input_file) => input = input_file.trim().to_string(),
        Err(_) => panic!("error reading file"),
    }

    let barcodes = input
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    println!(
        "part 1: smallest instructions set = {}",
        smallest_instruction_set_all(&barcodes)
    );

    let joined : Vec<char> = barcodes.iter().flatten().copied().collect();

    println!(
        "part 2: joined smallest instructions set = {}",
        smallest_instruction_set(&joined)
    );
}

fn smallest_instruction_set_all(barcodes: &[Vec<char>]) -> i32 {
    return barcodes
        .iter()
        .fold(0, |acc, barcode| acc + smallest_instruction_set(&barcode));
}

// first try to guess the cycle size. the smallest size possible is the total number of diverse
// chars in the string.
// then using the smallest possible cycle, try to see if there are any different letters on the
// same positions in the original string mod the cycle size. if there are then that cycle won't
// work and we try the next smallest one (+1)
// do this until we find a cycle size that could fit.
fn smallest_instruction_set(barcodes: &[char]) -> i32 {
    let text: String = barcodes.iter().copied().collect();
    println!("{text}");
    let min_len: usize = barcodes
        .iter()
        .copied()
        .collect::<HashSet<char>>()
        .iter()
        .filter(|&char| *char != '?')
        .collect::<HashSet<&char>>()
        .len();
    if min_len == 0 {
        return 1;
    }

    let mut smallest_cycle: usize = 1;

    for k in min_len..=barcodes.len() {
        let mut positions: HashMap<usize, char> = HashMap::new();
        let mut ok = true;
        for (i, char) in barcodes.iter().enumerate() {
            if *char == '?' {
                continue;
            }
            match positions.get(&(i % k)) {
                Some(saved_char) => {
                    if saved_char != char {
                        ok = false;
                        break;
                    }
                }
                None => {
                    positions.insert(i % k, *char);
                }
            }
        }
        if ok {
            smallest_cycle = k;
            break;
        }
    }

    return smallest_cycle.try_into().expect("negative i32");
}
