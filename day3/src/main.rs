use std::fs;

fn part1(input: &str) -> usize {
    let trees = gather_trees(input);
    let mut square_count = 0;
    for (i, t) in trees.iter().enumerate() {
        let right_distances = gather_rights(t, &trees[i + 1..]);
        for d in right_distances {
            if trees.contains(&(t.0 + d, t.1)) && trees.contains(&(t.0 + d, t.1 + d)) {
                square_count += 1;
            }
        }
    }
    square_count
}

fn gather_trees(input: &str) -> Vec<(usize, usize)> {
    let mut coords = Vec::new();
    for (i, row) in input.lines().enumerate() {
        for (j, c) in row.chars().enumerate() {
            if c == '#' {
                coords.push((i, j))
            }
        }
    }
    coords
}

fn gather_rights(tree: &(usize, usize), trees: &[(usize, usize)]) -> Vec<usize> {
    let mut distances = Vec::new();
    for t in trees {
        if t.0 == tree.0 {
            distances.push(t.1 - tree.1)
        }
    }
    distances
}

fn main() {
    let input = fs::read_to_string("day3/input.txt").expect("Failed to read input.txt");
    println!("Part 1: {}", part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input: String = fs::read_to_string("example1.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 1);
    }

    #[test]
    fn test_part1_example2() {
        let input: String = fs::read_to_string("example2.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 1);
    }

    #[test]
    fn test_part1_example3() {
        let input: String = fs::read_to_string("example3.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 1);
    }

    #[test]
    fn test_part1_example4() {
        let input: String = fs::read_to_string("example4.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 1);
    }

    #[test]
    fn test_part1_example5() {
        let input: String = fs::read_to_string("example5.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 2);
    }

    #[test]
    fn test_part1_example6() {
        let input: String = fs::read_to_string("example6.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 2);
    }

    #[test]
    fn test_part1_example7() {
        let input: String = fs::read_to_string("example7.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 2);
    }

    #[test]
    fn test_part1_example8() {
        let input: String = fs::read_to_string("example8.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 2);
    }

    #[test]
    fn test_part1_example9() {
        let input: String = fs::read_to_string("example9.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 5);
    }

    #[test]
    fn test_part1_example10() {
        let input: String =
            fs::read_to_string("example10.txt").expect("failed to read example.txt");
        assert_eq!(part1(&input), 30);
    }
}
