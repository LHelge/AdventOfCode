use aoc::{problem::*, utils::*, *};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    Ground,
    Tree,
}

impl TryFrom<char> for Spot {
    type Error = AoCError;

    fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            '.' => Ok(Spot::Ground),
            '#' => Ok(Spot::Tree),
            c => Err(AoCError::UnexpectedCharacter(c)),
        }
    }
}

struct Problem {
    forest: Vec2d<Spot>,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2026;
    const DAY: u8 = 3;

    fn parse(input: &str) -> Result<Self> {
        Ok(Problem {
            forest: input.parse()?,
        })
    }

    fn part1(&self) -> Result<u64> {
        let mut squares = 0;

        for (tl, &spot) in self.forest.iter() {
            if spot == Spot::Tree {
                let mut size = 1;

                let mut br = Distance::new(size, size);
                while self.forest.size().contains(tl + br) {
                    let tr = Distance::new(0, size);
                    let bl = Distance::new(size, 0);
                    br = Distance::new(size, size);

                    match (
                        self.forest.get(tl),
                        self.forest.get(tl + tr),
                        self.forest.get(tl + bl),
                        self.forest.get(tl + br),
                    ) {
                        (_, _, _, None) => break,
                        (
                            Some(Spot::Tree),
                            Some(Spot::Tree),
                            Some(Spot::Tree),
                            Some(Spot::Tree),
                        ) => squares += 1,
                        _ => (),
                    }

                    size += 1;
                }
            }
        }

        Ok(squares)
    }

    fn part2(&self) -> Result<u64> {
        let mut squares = 0;

        for (tl, &spot) in self.forest.iter() {
            if spot == Spot::Tree {
                let mut size = 1;

                while self.forest.size().contains(tl + Distance::new(size, size)) {
                    let mut tl = tl;
                    let mut tr = tl + Distance::new(0, size);
                    let mut bl = tl + Distance::new(size, 0);
                    let mut br = tl + Distance::new(size, size);

                    for _ in 0..=(size / 2) {
                        print!("Testing: {size} ({tl}, {tr}, {bl}, {br}) ");
                        match (
                            self.forest.get(tl),
                            self.forest.get(tr),
                            self.forest.get(bl),
                            self.forest.get(br),
                        ) {
                            (
                                Some(Spot::Tree),
                                Some(Spot::Tree),
                                Some(Spot::Tree),
                                Some(Spot::Tree),
                            ) => {
                                squares += 1;
                                println!("Hit!")
                            }
                            _ => println!("miss"),
                        }

                        tl = tl + Direction::East;
                        tr = tr + Direction::South;
                        br = br + Direction::West;
                        bl = bl + Direction::North
                    }

                    size += 1;
                }
            }
        }

        Ok(squares)
    }
}

fn main() -> Result<()> {
    Problem::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples1() -> Result<()> {
        let input = r#"#..#
.##.
.##.
#..#"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 2);

        Ok(())
    }

    #[test]
    fn examples2() -> Result<()> {
        let input = r#".#...
....#
.....
#....
...#."#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 1);

        Ok(())
    }
}
