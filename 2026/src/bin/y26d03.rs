use std::ops::Sub;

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

struct Square([Position; 4]);

impl Square {
    fn new(top_left: Position, size: isize, rotation: isize) -> Self {
        Self([
            top_left,
            top_left + Distance::new(size - rotation, rotation),
            top_left + Distance::new(-rotation, size - rotation),
            top_left + Distance::new(size - 2 * rotation, size),
        ])
    }
}

struct Problem {
    forest: Vec2d<Spot>,
}

impl Problem {
    fn has_tree_corners(&self, square: &Square) -> bool {
        square
            .0
            .iter()
            .all(|&pos| matches!(self.forest.get(pos), Some(Spot::Tree)))
    }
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
                let max_size = self
                    .forest
                    .width()
                    .sub(tl.x)
                    .min(self.forest.height().sub(tl.y)) as isize;

                for size in 1..max_size {
                    if self.has_tree_corners(&Square::new(tl, size, 0)) {
                        squares += 1;
                    }
                }
            }
        }

        Ok(squares)
    }

    fn part2(&self) -> Result<u64> {
        let mut squares = 0;

        for (tl, &spot) in self.forest.iter() {
            if spot == Spot::Tree {
                let max_size = self
                    .forest
                    .width()
                    .sub(tl.x)
                    .max(self.forest.height().sub(tl.y)) as isize;

                for size in 1..max_size {
                    for rotation in 0..size {
                        if self.has_tree_corners(&Square::new(tl, size, rotation)) {
                            squares += 1;
                        }
                    }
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
        let input = r#"#...#
.....
.....
.....
#...#"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1);

        Ok(())
    }

    #[test]
    fn examples2() -> Result<()> {
        let input = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 6);
        Ok(())
    }

    #[test]
    fn examples3() -> Result<()> {
        let input = r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 6);

        Ok(())
    }

    #[test]
    fn examples4() -> Result<()> {
        let input = r#"..#..
.....
#...#
.....
..#.."#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 1);

        Ok(())
    }
}
