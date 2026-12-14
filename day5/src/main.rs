use std::collections::HashSet;
use std::fs;

enum Operation {
    Bksp,
    Oct,
    Replace(String, String),
    Div(usize),
    Mult(usize),
    Append(usize),
}

fn parse(input: &str) -> Vec<Operation> {
    let buttons: Vec<&str> = input.trim().split(" ").collect();
    let mut operations = Vec::new();
    for button in buttons {
        let op = match button {
            "[bksp]" => Operation::Bksp,
            "[oct]" => Operation::Oct,
            v if v.contains("->") => {
                let mut but = button[1..].to_string();
                but.pop();
                let (from, to) = but.split_once("->").unwrap();
                Operation::Replace(from.to_string(), to.to_string())
            }
            v if v.starts_with("[/") => {
                let mut but = button[2..].to_string();
                but.pop();
                Operation::Div(but.parse::<usize>().unwrap())
            }
            v if v.starts_with("[*") => {
                let mut but = button[2..].to_string();
                but.pop();
                Operation::Mult(but.parse::<usize>().unwrap())
            }
            _ => {
                let mut but = button[1..].to_string();
                but.pop();
                Operation::Append(but.parse::<usize>().unwrap())
            }
        };
        operations.push(op);
    }
    operations
}

fn part1(input: &str) -> usize {
    let operations = parse(input);
    let mut numbers: HashSet<usize> = vec![0].into_iter().collect();

    for _ in 0..3 {
        let mut new_numbers = HashSet::<usize>::new();
        for operation in &operations {
            for number in numbers.clone() {
                new_numbers.insert(push_button(operation, number));
            }
        }
        numbers.extend(new_numbers);
    }

    numbers.iter().sum()
}

fn push_button(operation: &Operation, number: usize) -> usize {
    let result = match operation {
        Operation::Bksp => number / 10,
        Operation::Oct => {
            let str_number = format!("{number:o}");
            str_number.parse::<usize>().unwrap()
        }
        Operation::Replace(from, to) => {
            let mut str_number = number.to_string();
            str_number = str_number.replace(from, to);
            str_number.parse::<usize>().unwrap()
        }
        Operation::Div(div) => number / div,
        Operation::Mult(mult) => number * mult,
        Operation::Append(appendix) => number * 10 + appendix,
    };
    if result < 10000 {
        return result;
    }
    number
}

fn part2(input: &str) -> usize {
    let operations = parse(input);
    let mut numbers: HashSet<usize> = vec![0].into_iter().collect();
    let mut nb_check = HashSet::<usize>::new();

    while numbers != nb_check {
        let mut new_numbers = HashSet::<usize>::new();
        for operation in &operations {
            for number in numbers.clone() {
                new_numbers.insert(push_button(operation, number));
            }
        }
        nb_check = numbers.clone();
        numbers.extend(new_numbers.clone());
    }

    numbers.iter().sum()
}

fn main() {
    let input = fs::read_to_string("day5/input.txt").expect("Failed to read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input: String = fs::read_to_string("example.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 4268);
    }

    #[test]
    fn test_part2_example() {
        let input: String = fs::read_to_string("example.txt").expect("failed to read example.txt");
        assert_eq!(part2(&input), 35332647);
    }
}

