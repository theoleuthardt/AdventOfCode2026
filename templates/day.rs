//! Tag {{DAY}}: https://adventofcode.com/2026/day/{{DAY}}

fn part1(input: &str) -> u64 {
    todo!("Teil 1 lösen: {} Zeilen Input", input.lines().count())
}

fn part2(input: &str) -> u64 {
    todo!("Teil 2 lösen: {} Zeilen Input", input.lines().count())
}

fn main() {
    let input = aoc2026::read_input({{DAY}});
    println!("Teil 1: {}", part1(&input));
    println!("Teil 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    #[ignore = "Beispiel und erwartetes Ergebnis aus der Aufgabe eintragen"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "Beispiel und erwartetes Ergebnis aus der Aufgabe eintragen"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
