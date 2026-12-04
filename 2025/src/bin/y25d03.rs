use aoc::{problem::*, *};

fn get_max_joltage(bank: &[u8], num: usize) -> u64 {
    if num == 0 {
        return 0;
    }

    let mut joltage = 0;

    for digit in (0..=9).rev() {
        if let Some(index) = bank[..=(bank.len() - num)].iter().position(|&d| d == digit) {
            joltage += digit as u64 * 10u64.pow(num as u32 - 1);
            joltage += get_max_joltage(&bank[(index + 1)..], num - 1);
            break;
        }
    }

    joltage
}

struct Problem {
    banks: Vec<Vec<u8>>,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2025;
    const DAY: u8 = 3;

    fn parse(input: &str) -> Result<Self> {
        Ok(Self {
            banks: input
                .lines()
                .map(|l| l.bytes().map(|c| c - b'0').collect())
                .collect(),
        })
    }

    fn part1(&self) -> Result<u64> {
        Ok(self.banks.iter().map(|bank| get_max_joltage(bank, 2)).sum())
    }

    fn part2(&self) -> Result<u64> {
        Ok(self
            .banks
            .iter()
            .map(|bank| get_max_joltage(bank, 12))
            .sum())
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
        let input = r#"987654321111111
811111111111119
234234234234278
818181911112111
"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 357);
        assert_eq!(problem.part2()?, 3121910778619);

        Ok(())
    }
}
