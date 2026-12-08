use aoc::{problem::*, *};

struct Problem {
    seed: String,
    start: usize,
    length: usize,
}

fn password_generator(seed: &str, start: usize, length: usize) -> String {
    let mut seed = seed.to_owned();

    let mut n = 0usize;
    loop {
        let chunk: String = seed[..=n].chars().rev().collect();
        seed.push_str(&chunk);

        if n + seed.len() > (start + length) {
            return seed[(start - n - 1)..(start - n + length - 1)].to_owned();
        }

        n += 1;

        seed = seed[1..].to_owned();
    }
}

impl AoCProblem for Problem {
    type Solution1 = String;
    type Solution2 = String;

    const YEAR: u16 = 2026;
    const DAY: u8 = 8;

    fn parse(input: &str) -> Result<Self> {
        let mut lines = input.lines();

        let seed = lines
            .next()
            .ok_or(AoCError::BadInput)?
            .strip_prefix("Seed: ")
            .ok_or(AoCError::BadInput)?
            .to_owned();
        let start = lines
            .next()
            .ok_or(AoCError::BadInput)?
            .strip_prefix("Password start: ")
            .ok_or(AoCError::BadInput)?
            .parse()?;
        let length = lines
            .next()
            .ok_or(AoCError::BadInput)?
            .strip_prefix("Password length: ")
            .ok_or(AoCError::BadInput)?
            .parse()?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        Ok(password_generator(&self.seed, self.start, self.length))
    }

    fn part2(&self) -> Result<Self::Solution2> {
        Err(AoCError::Unsolved)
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
        let input = r#"Seed: abcde
Password start: 60
Password length: 8"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, "dceacbed");
        //assert_eq!(problem.part2()?, "edebcaac");

        Ok(())
    }
}
