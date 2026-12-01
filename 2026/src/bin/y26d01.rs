use aoc::{problem::*, utils::*, *};
use itertools::Itertools;

struct Problem {
    sorted_ids: Vec<u64>,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2026;
    const DAY: u8 = 1;

    fn parse(input: &str) -> Result<Self> {
        let sorted_ids = input
            .parse_lines::<u64>()?
            .into_iter()
            .counts()
            .into_iter()
            .sorted_by_key(|(_, count)| *count)
            .map(|(id, _)| id)
            .collect();

        Ok(Self { sorted_ids })
    }

    fn part1(&self) -> Result<u64> {
        Ok(self.sorted_ids.iter().rev().take(3).product())
    }

    fn part2(&self) -> Result<u64> {
        Ok(self.sorted_ids.iter().take(3).product())
    }
}

fn main() -> Result<()> {
    Problem::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() -> Result<()> {
        let input = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 186276);

        assert_eq!(problem.part2()?, 193050);

        Ok(())
    }
}
