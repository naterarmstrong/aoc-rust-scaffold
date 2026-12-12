const DAY: u8 = {{DAY}};

fn main() {
    let input = aoc_rust::read_input(DAY);
    aoc_rust::run(DAY, &input, part1, part2);
}

fn part1(_input: &str) -> Option<u64> {
    None
}

fn part2(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example input here (or use `aoc_rust::read_example(DAY)` for large examples).
    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), None);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), None);
    }
}
