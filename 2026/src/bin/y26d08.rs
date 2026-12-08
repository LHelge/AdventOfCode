use aoc::{problem::*, *};

struct PasswordGenerator {
    seed: Vec<u8>,
}

impl PasswordGenerator {
    // Assumes only ASCII
    fn new(seed: &str) -> Self {
        Self {
            seed: seed.as_bytes().into(),
        }
    }

    fn generate(&self, start: usize, length: usize) -> String {
        (start..(start + length))
            .map(|pos| self.char_at(pos))
            .collect()
    }

    fn char_at(&self, pos: usize) -> char {
        // Character are within seed
        if pos < self.seed.len() {
            return self.seed[pos] as char;
        }

        // Extra characters after the seed
        let tail = pos - self.seed.len() + 1;

        // How many iterations needed to get sufficient langth,
        // and how many characters was added in the last iteration
        let (n, added) = Self::triangular(tail);

        // Offset from the end for the searched character
        let r_offset = added - tail;

        // Offset from the start for the origin of the searched character
        let pos = n - 1 + r_offset;

        // recurse
        self.char_at(pos)
    }

    // Calculate N and size for triangular series (https://en.wikipedia.org/wiki/Triangular_number)
    fn triangular(x: usize) -> (usize, usize) {
        let mut n = ((8 * x + 1).isqrt() - 1) / 2;

        if n * (n + 1) / 2 < x {
            n += 1;
        }

        let size = n * (n + 1) / 2;

        (n, size)
    }
}

struct Problem {
    pwd: PasswordGenerator,
    start: usize,
    length: usize,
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
        let pwd = PasswordGenerator::new(&seed);

        let start: usize = lines
            .next()
            .ok_or(AoCError::BadInput)?
            .strip_prefix("Password start: ")
            .ok_or(AoCError::BadInput)?
            .parse()?;
        let start = start - 1; // make zero-index

        let length = lines
            .next()
            .ok_or(AoCError::BadInput)?
            .strip_prefix("Password length: ")
            .ok_or(AoCError::BadInput)?
            .parse()?;

        Ok(Self { pwd, start, length })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        Ok(self.pwd.generate(self.start, self.length))
    }

    fn part2(&self) -> Result<Self::Solution2> {
        Ok(self.pwd.generate(self.start + 100000000000000, self.length))
    }
}

fn main() -> Result<()> {
    Problem::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_at_test() {
        let pwd = PasswordGenerator::new("abcde");

        assert_eq!(pwd.char_at(3), 'd');
        assert_eq!(pwd.char_at(5), 'a');
        assert_eq!(pwd.char_at(6), 'c');
        assert_eq!(pwd.char_at(45), 'a');
    }

    #[test]
    fn examples() -> Result<()> {
        let input = r#"Seed: abcde
Password start: 60
Password length: 8"#;

        //  0: abcde
        //  1: abcdea
        //  2: abcdeacb
        //  3: abcdeacbedc
        //  4: abcdeacbedccaed
        //  5: abcdeacbedccaedebcae
        //  6: abcdeacbedccaedebcaecdebca
        //  7: abcdeacbedccaedebcaecdebcaaccdebc
        //  8: abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
        //  9: abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
        // 10: abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
        // 11: abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, "dceacbed");
        assert_eq!(problem.part2()?, "edebcaac");

        Ok(())
    }
}
