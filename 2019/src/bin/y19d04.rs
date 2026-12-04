use std::ops::RangeInclusive;

use aoc::{problem::*, *};

#[derive(Debug)]
struct Chunk {
    c: char,
    n: usize,
}

trait StringChunker {
    fn chunks(&self) -> Vec<Chunk>;
}

impl StringChunker for String {
    fn chunks(&self) -> Vec<Chunk> {
        let mut chunks = Vec::new();

        let mut chars = self.chars();

        if let Some(first) = chars.next() {
            let mut chunk = Chunk { c: first, n: 1 };

            for c in chars {
                if chunk.c == c {
                    chunk.n += 1;
                } else {
                    chunks.push(chunk);
                    chunk = Chunk { c, n: 1 };
                }
            }

            chunks.push(chunk);
        }

        chunks
    }
}

trait PasswordValidator {
    fn is_valid1(&self) -> bool;
    fn is_valid2(&self) -> bool;
}

impl PasswordValidator for u64 {
    fn is_valid1(&self) -> bool {
        let chunks = self.to_string().chunks();

        for w in chunks.as_slice().windows(2) {
            if !w[0].c.is_numeric() || !w[1].c.is_numeric() || w[0].c > w[1].c {
                return false;
            }
        }

        chunks.iter().any(|c| c.n > 1)
    }

    fn is_valid2(&self) -> bool {
        let chunks = self.to_string().chunks();

        for w in chunks.as_slice().windows(2) {
            if !w[0].c.is_numeric() || !w[1].c.is_numeric() || w[0].c > w[1].c {
                return false;
            }
        }

        chunks.iter().any(|c| c.n == 2)
    }
}

struct Problem {
    range: RangeInclusive<u64>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2019;
    const DAY: u8 = 4;

    fn parse(input: &str) -> Result<Self> {
        let (from, to) = input.split_once('-').ok_or(AoCError::BadInput)?;
        let from = from.parse().map_err(|_| AoCError::BadInput)?;
        let to = to.parse().map_err(|_| AoCError::BadInput)?;
        Ok(Self { range: from..=to })
    }

    fn part1(&self) -> Result<usize> {
        Ok(self.range.clone().filter(|pin| pin.is_valid1()).count())
    }

    fn part2(&self) -> Result<usize> {
        Ok(self.range.clone().filter(|pin| pin.is_valid2()).count())
    }
}

fn main() -> Result<()> {
    println!("{}", Problem::solve_input("165432-707912")?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let input = r#"111111-111111"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1);
        assert_eq!(problem.part2()?, 0);

        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let input = r#"223450-223450"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 0);
        assert_eq!(problem.part2()?, 0);

        Ok(())
    }

    #[test]
    fn example3() -> Result<()> {
        let input = r#"123789-123789"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 0);
        assert_eq!(problem.part2()?, 0);

        Ok(())
    }

    #[test]
    fn example4() -> Result<()> {
        let input = r#"112233-112233"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1);
        assert_eq!(problem.part2()?, 1);

        Ok(())
    }

    #[test]
    fn example5() -> Result<()> {
        let input = r#"123444-123444"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1);
        assert_eq!(problem.part2()?, 0);

        Ok(())
    }

    #[test]
    fn example6() -> Result<()> {
        let input = r#"111122-111122"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1);
        assert_eq!(problem.part2()?, 1);

        Ok(())
    }
}
