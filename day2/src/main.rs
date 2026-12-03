use std::fs;

fn part1(input: &str) -> usize {
    let waypoint_pattern = "roygbvroygbv";
    let mut current_wp = 'r';
    let mut distance = 0;

    for waypoint in input.trim().chars() {
        distance += waypoint_pattern[waypoint_pattern.find(current_wp).unwrap() + 1..]
            .find(waypoint)
            .unwrap()
            + 1;
        current_wp = waypoint;
    }
    distance
}

fn part2(mut input: String) -> usize {
    let waypoint_pattern = "roygbvroygbv";
    let mut current_wp = 'r';
    let mut distance = 0;

    for _ in 0..input.len() {
        let pattern_slice =
            &waypoint_pattern[waypoint_pattern.find(current_wp).unwrap() + 1..][..6];
        for instr in pattern_slice.chars().rev() {
            if input.find(instr).is_some() {
                distance += waypoint_pattern[waypoint_pattern.find(current_wp).unwrap() + 1..]
                    .find(instr)
                    .unwrap()
                    + 1;
                input = remove_instruction(&mut input, instr);
                current_wp = instr;
                break;
            }
        }
    }
    distance
}

fn remove_instruction(program: &mut str, instruction: char) -> String {
    let parts = program.split_once(instruction).unwrap();
    parts.0.to_owned() + parts.1
}

fn main() {
    let input = fs::read_to_string("day2/input.txt").expect("Failed to read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(input));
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
    fn test_part1_example2() {
        let input: String = fs::read_to_string("example2.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 11);
    }

    #[test]
    fn test_part1_example3() {
        let input: String = fs::read_to_string("example3.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 30);
    }

    #[test]
    fn test_part1_example4() {
        let input: String = fs::read_to_string("example4.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 35);
    }

    #[test]
    fn test_part2_example5() {
        let input: String = fs::read_to_string("example5.txt").expect("failed to read example.txt");
        assert_eq!(part2(input), 32);
    }

    #[test]
    fn test_part2_example6() {
        let input: String = fs::read_to_string("example6.txt").expect("failed to read example.txt");
        assert_eq!(part2(input), 33);
    }

    #[test]
    fn test_part2_example7() {
        let input: String = fs::read_to_string("example7.txt").expect("failed to read example.txt");
        assert_eq!(part2(input), 55);
    }

    #[test]
    fn test_part2_example8() {
        let input: String = fs::read_to_string("example8.txt").expect("failed to read example.txt");
        assert_eq!(part2(input), 103);
    }
}
