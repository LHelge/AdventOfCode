use aoc::{problem::*, utils::*, *};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = AoCError;

    fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            '?' => Ok(Color::Unknown),
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            c => Err(AoCError::UnexpectedCharacter(c)),
        }
    }
}

#[derive(Debug, Clone)]
struct Barcode(Vec<Color>);

impl FromStr for Barcode {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        Ok(Self(s.parse_chars()?))
    }
}

impl Barcode {
    fn instructions_needed(&self) -> usize {
        for p in 1..self.0.len() {
            let mut seen = vec![None; p];
            let ok = self.0.iter().enumerate().all(|(i, &c)| {
                if c == Color::Unknown {
                    return true;
                }
                match seen[i % p] {
                    None => {
                        seen[i % p] = Some(c);
                        true
                    }
                    Some(prev) => prev == c,
                }
            });
            if ok {
                return p;
            }
        }

        // No pattern found
        self.0.len()
    }
}

struct Problem {
    barcodes: Vec<Barcode>,
    long_barcode: Barcode,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2026;
    const DAY: u8 = 4;

    fn parse(input: &str) -> Result<Self> {
        Ok(Self {
            barcodes: input.parse_lines()?,
            long_barcode: Barcode(input.replace("\n", "").parse_chars()?),
        })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        Ok(self.barcodes.iter().map(Barcode::instructions_needed).sum())
    }

    fn part2(&self) -> Result<Self::Solution2> {
        Ok(self.long_barcode.instructions_needed())
    }
}

fn main() -> Result<()> {
    Problem::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_single() -> Result<()> {
        let input = r#"rgbrgbrgbr"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 3);

        Ok(())
    }

    #[test]
    fn examples() -> Result<()> {
        let input = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 16);

        Ok(())
    }

    #[test]
    fn examples2() -> Result<()> {
        let input = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 16);

        Ok(())
    }
}
