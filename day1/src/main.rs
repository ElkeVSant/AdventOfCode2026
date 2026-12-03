use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn part1(input: &str) -> i32 {
    let inventory = build_inventory(input);
    let mut sorted_inventory: Vec<(&&str, &i32)> = inventory.iter().collect();
    sorted_inventory.sort_by_key(|(_id, count)| Reverse(**count));
    multiply_ids(sorted_inventory)
}

fn build_inventory(input: &str) -> HashMap<&str, i32> {
    let mut inventory = HashMap::new();
    for id in input.lines() {
        inventory
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    inventory
}

fn multiply_ids(sorted_inventory: Vec<(&&str, &i32)>) -> i32 {
    sorted_inventory[0].0.parse::<i32>().unwrap()
        * sorted_inventory[1].0.parse::<i32>().unwrap()
        * sorted_inventory[2].0.parse::<i32>().unwrap()
}

fn part2(input: &str) -> i32 {
    let inventory = build_inventory(input);

    let mut sorted_inventory: Vec<(&&str, &i32)> = inventory.iter().collect();
    sorted_inventory.sort_by_key(|(_id, count)| **count);
    multiply_ids(sorted_inventory)
}

fn main() {
    let input = fs::read_to_string("day1/input.txt").expect("Failed to read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input: String = fs::read_to_string("example.txt").expect("Failed to read example.txt");
        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part2_example() {
        let input: String = fs::read_to_string("example.txt").expect("Failed to read example.txt");
        assert_eq!(part2(&input), 193050);
    }
}
