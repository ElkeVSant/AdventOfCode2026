use std::collections::{HashSet, VecDeque};
use std::fs;

fn part1(input: &str) -> usize {
    let mut instr_count = 0;
    for line in input.trim().lines() {
        let barcode: Vec<char> = line.chars().collect();
        let mut colours: HashSet<char> = barcode.iter().filter(|c| **c != '?').copied().collect();
        if colours.is_empty() {
            colours.insert('r');
        };
        let mut patterns: VecDeque<String> = if let '?' = barcode[0] {
            VecDeque::from(colours.iter().map(|c| c.to_string()).collect::<Vec<_>>())
        } else {
            VecDeque::from([barcode[0].to_string()])
        };
        while let Some(pattern) = patterns.pop_front() {
            if check_match(&barcode, pattern.chars().collect()) {
                instr_count += pattern.len();
                break;
            } else {
                let options = if let '?' = barcode[pattern.len()] {
                    colours.iter().map(|c| c.to_string()).collect::<Vec<_>>()
                } else {
                    vec![barcode[pattern.len()].to_string()]
                };
                for o in options {
                    patterns.push_back(pattern.to_owned() + &o);
                }
            }
        }
    }
    instr_count
}

fn check_match(barcode: &[char], pattern: Vec<char>) -> bool {
    for (i, c) in barcode.iter().enumerate() {
        if c != &'?' && c != &pattern[i % pattern.len()] {
            return false;
        }
    }
    true
}

fn part2(input: &str) -> usize {
    let barcode: Vec<char> = input.replace("\n", "").chars().collect();
    let mut instr_count = 0;
    let mut patterns: VecDeque<String> = VecDeque::from([barcode[0].to_string()]);
    while let Some(pattern) = patterns.pop_front() {
        if check_soft_match(&barcode, pattern.chars().collect()) {
            instr_count += pattern.len();
            break;
        } else {
            let option = barcode[pattern.len()].to_string();
            patterns.push_back(pattern.to_owned() + &option);
        }
    }
    instr_count
}

fn check_soft_match(barcode: &[char], pattern: Vec<char>) -> bool {
    for (i, c) in barcode.iter().enumerate() {
        let p = pattern[i % pattern.len()];
        if c != &'?' && p != '?' && c != &p {
            return false;
        }
    }
    !pattern.iter().all(|p| p == &'?')
}

fn main() {
    let input = fs::read_to_string("day4/input.txt").expect("Failed to read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input: String = fs::read_to_string("example1.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 16);
    }

    #[test]
    fn test_part2_example2() {
        let input: String = fs::read_to_string("example2.txt").expect("failed to read example.txt");
        assert_eq!(part2(&input), 16);
    }
}
