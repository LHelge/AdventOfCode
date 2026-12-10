use aoc::{
    problem::*,
    utils::{Position, SimpleDirection as Instr, Vec2d},
    *,
};
use pathfinding::prelude::bfs;
use std::{fmt::Display, str::FromStr};
use strum::IntoEnumIterator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = AoCError;

    fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            c => Err(AoCError::UnexpectedCharacter(c)),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Path => write!(f, "."),
            Tile::Crystal => write!(f, "#"),
            Tile::Robot => write!(f, "@"),
            Tile::Shelter => write!(f, "S"),
        }
    }
}

struct Region(Vec2d<Tile>);

impl FromStr for Region {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Region {
    fn robots(&self) -> Vec<Position> {
        self.0
            .iter()
            .filter_map(|(p, t)| if *t == Tile::Robot { Some(p) } else { None })
            .collect()
    }

    fn find_path(&self, robot: Position) -> Option<Vec<Position>> {
        bfs(
            &robot,
            |p| {
                Instr::iter()
                    .filter_map(|inst| {
                        let p = *p + inst;
                        match self.0.get(p) {
                            Some(Tile::Path) | Some(Tile::Shelter) => Some(p),
                            _ => None,
                        }
                    })
                    .collect::<Vec<Position>>()
            },
            |p| self.0.get(*p).is_some_and(|t| *t == Tile::Shelter),
        )
    }

    fn total(&self) -> usize {
        self.robots()
            .iter()
            .map(|robot| self.find_path(*robot).unwrap().len() - 1)
            .sum()
    }
}

struct Problem {
    regions: Vec<Region>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = u64;

    const YEAR: u16 = 2026;
    const DAY: u8 = 10;

    fn parse(input: &str) -> Result<Self> {
        let regions = input.split("\n\n").map(|r| r.parse().unwrap()).collect();

        Ok(Self { regions })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        Ok(self.regions.iter().map(|region| region.total()).product())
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
    fn first() -> Result<()> {
        let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 28);

        Ok(())
    }

    #[test]
    fn examples() -> Result<()> {
        let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 48384);

        Ok(())
    }
}
