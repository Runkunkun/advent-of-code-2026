use std::fs;

pub fn solution_1() {
    let program_input = fs::read_to_string("input/puzzle_2/input_1.txt")
        .expect("Should have been able to read the file");

    let waypoints: String = String::from("roygbvroygbv");
    let mut traveled_space = 0;
    let mut starting_point = 'r';

    for instruction in program_input.trim().chars() {
        traveled_space += space_traveled(&waypoints, starting_point, instruction);
        starting_point = instruction;
    }

    println!("Traveled Space: {}", traveled_space)
}

fn space_traveled(text: &str, start: char, end: char) -> i32 {
    let count = text
        .split_once(start)
        .and_then(|(_, after)| after.split_once(end))
        .map(|(between, _)| between.chars().count())
        .unwrap_or(0);

    (count + 1) as i32
}
