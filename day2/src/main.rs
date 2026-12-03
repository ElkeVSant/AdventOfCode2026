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

fn main() {
    let input = fs::read_to_string("day2/input.txt").expect("Failed to read input.txt");
    println!("Part 1: {}", part1(&input));
    // println!("Part 2: {}", part2(&input));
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
}

