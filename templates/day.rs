//! Day {{DAY}}: https://adventofcode.com/2026/day/{{DAY}}

fn part1(input: &str) -> u64 {
    todo!("solve part 1: {} lines of input", input.lines().count())
}

fn part2(input: &str) -> u64 {
    todo!("solve part 2: {} lines of input", input.lines().count())
}

fn main() {
    let input = aoc2026::read_input({{DAY}});
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    #[ignore = "paste the example and its expected result from the puzzle"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "paste the example and its expected result from the puzzle"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
