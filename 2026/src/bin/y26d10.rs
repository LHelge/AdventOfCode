use aoc::{
    problem::*,
    utils::{Position, SimpleDirection as Instr, Vec2d},
    *,
};
use pathfinding::prelude::*;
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

struct Region {
    grid: Vec2d<Tile>,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

impl FromStr for Region {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let grid: Vec2d<Tile> = s.parse()?;

        let robots = grid
            .iter()
            .filter_map(|(p, t)| match t {
                Tile::Robot => Some(p),
                _ => None,
            })
            .collect::<Vec<Position>>();

        let shelters = grid
            .iter()
            .filter_map(|(p, t)| match t {
                Tile::Shelter => Some(p),
                _ => None,
            })
            .collect::<Vec<Position>>();

        Ok(Self {
            grid,
            robots,
            shelters,
        })
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.grid)
    }
}

impl Region {
    fn find_path(&self, robot: Position) -> Option<Vec<Position>> {
        bfs(
            &robot,
            |p| {
                Instr::iter()
                    .filter_map(|inst| {
                        let p = *p + inst;
                        match self.grid.get(p) {
                            Some(Tile::Path) | Some(Tile::Shelter) => Some(p),
                            _ => None,
                        }
                    })
                    .collect::<Vec<Position>>()
            },
            |p| self.grid.get(*p).is_some_and(|t| *t == Tile::Shelter),
        )
    }

    fn find_common_path(&self) -> Option<usize> {
        let result = astar(
            &self.robots,
            |r| {
                Instr::iter()
                    .filter_map(|instr| {
                        let mut new = r.iter().map(|p| *p + instr).collect::<Vec<Position>>();

                        for i in 0..new.len() {
                            if self.grid.get(new[i]).is_some_and(|t| *t == Tile::Crystal) {
                                new[i] = r[i];
                            }
                        }

                        if &new == r { None } else { Some((new, 1)) }
                    })
                    .collect::<Vec<(Vec<Position>, usize)>>()
            },
            |h| {
                h.iter()
                    .zip(&self.shelters)
                    .map(|(r, s)| (*r - *s).manhattan())
                    .max()
                    .unwrap_or(0)
            },
            |g| g == &self.shelters,
        );

        result.map(|(_, c)| c)
    }

    fn total(&self) -> usize {
        self.robots
            .iter()
            .map(|robot| self.find_path(*robot).unwrap().len() - 1)
            .sum()
    }

    fn total_common(&self) -> usize {
        self.find_common_path().unwrap()
    }
}

struct Problem {
    regions: Vec<Region>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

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
        Ok(self
            .regions
            .iter()
            .map(|region| region.total_common())
            .product())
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
        assert_eq!(problem.part2()?, 21);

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
        assert_eq!(problem.part2()?, 21 * 16 * 34);

        Ok(())
    }
}
