use crate::puzzle_1::count_occurrences;
use std::{fs};

// src/puzzle_2.rs
pub const DISTANCE_MAP: [[u32; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

pub fn solution_1() {
    let program_input = fs::read_to_string("input/puzzle_2/input_1.txt")
        .expect("Should have been able to read the file");


    let program_input = map_roygbv(program_input.trim());

    let traveled_space = calculate_distance(&program_input);

    println!("Traveled Space: {}", traveled_space)
}

pub fn solution_2() {
    let program_input = fs::read_to_string("input/puzzle_2/input_1.txt")
        .expect("Should have been able to read the file");

    let program_input = map_roygbv(program_input.trim());

    let mut count_map = count_occurrences(program_input.chars());
    let mut starting_point = '0';
    let mut rearranged = String::new();

        while let Some(best_char) = ('0'..='5')
            .filter(|c| count_map.get(c).copied().unwrap_or(0) > 0)
            .max_by_key(|&c| DISTANCE_MAP[char_to_idx(starting_point)][char_to_idx(c)])
        {
            if let Some(count) = count_map.get_mut(&best_char) {
                *count -= 1;
            }

            rearranged.push(best_char);
            starting_point = best_char;
        }

    let traveled_space = calculate_distance(&rearranged);

    println!("Traveled Space: {}", traveled_space)
}

fn map_roygbv(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'r' => '0',
            'o' => '1',
            'y' => '2',
            'g' => '3',
            'b' => '4',
            'v' => '5',
            other => other,
        })
        .collect()
}

fn char_to_idx(c: char) -> usize {
    c.to_digit(10).unwrap() as usize
}

fn calculate_distance(input: &str) -> u32 {
    let mut traveled_space = 0;
    let mut starting_point: usize = 0;

    for instruction in input.chars() {
        if let Some(instruction_numeral) = instruction.to_digit(10) {
                    let target = instruction_numeral as usize;
                    traveled_space += DISTANCE_MAP[starting_point][target];
                    starting_point = target;
                }
    }

    traveled_space
}
