use aoc::{problem::*, *};
use std::num::ParseIntError;

#[memoize::memoize]
fn blink(stone: u64, blinks_left: usize) -> usize {
    if blinks_left == 0 {
        return 1;
    }

    if stone == 0 {
        return blink(1, blinks_left - 1);
    }

    let digits = stone.ilog10() + 1;
    if digits.is_multiple_of(2) {
        let power = 10u64.pow(digits / 2);

        let left = stone / power;
        let right = stone % power;

        blink(left, blinks_left - 1) + blink(right, blinks_left - 1)
    } else {
        blink(stone * 2024, blinks_left - 1)
    }
}

struct Problem {
    stones: Vec<u64>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2024;
    const DAY: u8 = 11;

    fn parse(input: &str) -> Result<Self> {
        Ok(Self {
            stones: input
                .split_whitespace()
                .map(|s| s.parse())
                .collect::<std::result::Result<Vec<u64>, ParseIntError>>()?,
        })
    }

    fn part1(&self) -> Result<usize> {
        Ok(self.stones.iter().map(|&stone| blink(stone, 25)).sum())
    }

    fn part2(&self) -> Result<usize> {
        Ok(self.stones.iter().map(|&stone| blink(stone, 75)).sum())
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
        let input = "125 17";

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 55312);
        assert_eq!(problem.part2()?, 65601038650482);

        Ok(())
    }
}
