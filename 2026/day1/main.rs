use std::collections::HashMap;

fn main() {
    let input_file = std::fs::read_to_string("input");
    let input: String;
    match input_file {
        Ok(input_file) => input = input_file,
        Err(_) => panic!("error reading file"),
    }

    // we have the file in input
    // println!("{input}");

    // now we have to count the 3 most common entries
    // let's convert to a list
    let items = input
        .lines()
        .map(|line| match line.parse::<i32>() {
            Ok(int) => int,
            Err(_) => panic!("could not convert to int"),
        })
        .collect::<Vec<i32>>();

    let mut counts: HashMap<i32, i32> = HashMap::new();

    // now we need to iterate over the list and count how many of each items there are
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }

    // for (k, v) in counts {
    //     println!("{k},{v}")
    // }

    // map to an array of tuples
    let mut tup = counts
        .iter()
        .map(|(k, v)| (*k, *v))
        .collect::<Vec<(i32, i32)>>();

    tup.sort_by(|(_, v), (_, v1)| v1.cmp(v));

    for (k, v) in &tup {
        println!("{k},{v}")
    }

    let result_max = tup
        .iter()
        .take(3)
        .map(|(k, _)| *k)
        .reduce(|acc, key| acc * key);

    match result_max {
        Some(result) => println!("max {result}"),
        None => panic!("3 items not found"),
    }

    let result_min = tup
        .iter()
        .rev()
        .take(3)
        .map(|(k, _)| *k)
        .reduce(|acc, key| acc * key);

    match result_min {
        Some(result) => println!("min {result}"),
        None => panic!("3 items not found"),
    }
}
