use std::collections::HashMap;
use std::hash::Hash;
use std::fs;

pub fn solution_1() {
    let item_id_input = fs::read_to_string("input/puzzle_1/input_1.txt")
        .expect("Should have been able to read the file");

    // lines() wäre auch möglioch gewesens
    let item_id_list = count_occurrences(item_id_input.split_terminator("\n"));

    let mut count_vec: Vec<_> = item_id_list.iter().collect();

    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    println!(
        "Most frequent ids in list: {} {} {}",
        count_vec[0].0, count_vec[1].0, count_vec[2].0
    );

    // counts.iter().take(3).map(|(id, _)| *id as u64).product::<u64>()
    println!(
        "Solution: {}",
        count_vec[0].0.parse::<i32>().unwrap()
            * count_vec[1].0.parse::<i32>().unwrap()
            * count_vec[2].0.parse::<i32>().unwrap()
    )
}

pub fn solution_2() {
    let item_id_input = fs::read_to_string("input/puzzle_1/input_1.txt")
        .expect("Should have been able to read the file");

    let mut item_id_list = HashMap::new();

    for id in item_id_input.split_terminator("\n") {
        *item_id_list.entry(id).or_insert(0) += 1;
    }

    let mut count_vec: Vec<_> = item_id_list.iter().collect();

    count_vec.sort_by(|a, b| a.1.cmp(b.1));

    println!(
        "Least frequent ids in list: {} {} {}",
        count_vec[0].0, count_vec[1].0, count_vec[2].0
    );

    println!(
        "Solution: {}",
        count_vec[0].0.parse::<i32>().unwrap()
            * count_vec[1].0.parse::<i32>().unwrap()
            * count_vec[2].0.parse::<i32>().unwrap()
    )
}

pub fn count_occurrences<I, T>(items: I) -> HashMap<T, usize>
where
    I: IntoIterator<Item = T>,
    T: Eq + Hash,
{
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}
