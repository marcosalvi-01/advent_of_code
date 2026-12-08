fn main() {
    // let input_file = std::fs::read_to_string("input");
    let input_file = std::fs::read_to_string("input.example");
    let input: String;
    match input_file {
        Ok(input_file) => input = input_file.trim().to_string(),
        Err(_) => panic!("error reading file"),
    }

    // need to check all the possible 3 sequences of button presses and sum the totals
    for token in input.split_whitespace() {}
}

// [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
fn append(displayed: i32, a: i32) -> i32 {
    if displayed == 0 {
        return a;
    }

    return format!("{displayed}{a}").parse().expect("not a number!");
}

// [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
fn mult(displayed: i32, a: i32) -> i32 {
    return displayed * a;
}

// [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
fn divide(displayed: i32, a: i32) -> i32 {
    return displayed / a;
}

// [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
fn replace(displayed: i32, a: i32, b: i32) -> i32 {
    return displayed
        .to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse()
        .expect("not a number!");
}

// [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
fn octal(displayed: i32) -> i32 {
    return format!("{displayed:o}").parse().expect("not a number!");
}

// [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
fn bksp(displayed: i32) -> i32 {
    let mut text = displayed.to_string();
    text.pop();
    return text.parse().expect("not a number!");
}

fn push_button(original_displayed: i32, button: String) -> i32 {
    println!("{button}");

    let mut displayed: i32 = 0;
    let button = button
        .strip_prefix('[')
        .and_then(|text| text.strip_suffix(']'))
        .expect("button must have surrounding brackets");

    let first: char = button.chars().next().expect("no last wtf!");
    let last: char = button.chars().last().expect("no last wtf!");

    if button.contains("*") {
        displayed = mult(
            displayed,
            last.to_digit(10).expect("not a number").try_into().unwrap(),
        );
    } else if button.contains("/") {
        displayed = divide(
            displayed,
            last.to_digit(10).expect("not a number").try_into().unwrap(),
        );
    } else if button.contains("bksp") {
        displayed = bksp(displayed);
    } else if button.contains("->") {
        displayed = replace(
            displayed,
            first
                .to_digit(10)
                .expect("not a number")
                .try_into()
                .unwrap(),
            last.to_digit(10).expect("not a number").try_into().unwrap(),
        );
    } else if button.contains("oct") {
        displayed = octal(displayed);
    } else {
        displayed = append(
            displayed,
            last.to_digit(10).expect("not a number").try_into().unwrap(),
        )
    }

    return displayed;
}
