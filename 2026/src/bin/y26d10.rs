use aoc::{
    problem::*,
    utils::{Actions, Heuristic, Position, SimpleDirection as Instruction, Vec2d},
    *,
};
use std::str::FromStr;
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

struct Region {
    grid: Vec2d<Tile>,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

impl FromStr for Region {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let grid: Vec2d<Tile> = s.parse()?;

        // Assumes robots and shelters are ordered and on the same row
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

impl Region {
    fn individual(&self) -> usize {
        self.robots
            .iter()
            .zip(&self.shelters)
            .map(|(robot, shelter)| {
                Single {
                    grid: &self.grid,
                    start: *robot,
                    end: *shelter,
                }
                .astar()
                .unwrap()
                .1
            })
            .sum()
    }

    fn broadcast(&self) -> usize {
        Broadcast {
            grid: &self.grid,
            starts: &self.robots,
            ends: &self.shelters,
        }
        .astar()
        .unwrap()
        .1
    }
}

struct Single<'a> {
    grid: &'a Vec2d<Tile>,
    start: Position,
    end: Position,
}

impl Actions for Single<'_> {
    type Action = Instruction;
    type State = Position;

    fn start(&self) -> Self::State {
        self.start
    }

    fn actions(&self, _state: &Self::State) -> impl IntoIterator<Item = Self::Action> {
        Instruction::iter()
    }

    fn apply(&self, state: &Self::State, action: &Self::Action) -> Option<Self::State> {
        let pos = *state + *action;

        match self.grid.get(pos) {
            Some(Tile::Path) | Some(Tile::Shelter) => Some(pos),
            _ => None,
        }
    }

    fn success(&self, state: &Self::State) -> bool {
        *state == self.end
    }
}

impl Heuristic for Single<'_> {
    fn heuristic(&self, state: &Self::State) -> usize {
        (*state - self.end).manhattan()
    }
}

struct Broadcast<'a> {
    grid: &'a Vec2d<Tile>,
    starts: &'a Vec<Position>,
    ends: &'a Vec<Position>,
}

impl Actions for Broadcast<'_> {
    type Action = Instruction;
    type State = Vec<Position>;

    fn start(&self) -> Self::State {
        self.starts.clone()
    }

    fn actions(&self, _state: &Self::State) -> impl IntoIterator<Item = Self::Action> {
        Instruction::iter()
    }

    fn apply(&self, state: &Self::State, action: &Self::Action) -> Option<Self::State> {
        let mut pos: Vec<Position> = state.iter().map(|p| *p + *action).collect();

        for i in 0..pos.len() {
            // If robot ended up on crystal, move back
            if self.grid.get(pos[i]).is_some_and(|t| *t == Tile::Crystal) {
                pos[i] = state[i];
            }
        }

        Some(pos)
    }

    fn success(&self, state: &Self::State) -> bool {
        state == self.ends
    }
}

impl Heuristic for Broadcast<'_> {
    fn heuristic(&self, state: &Self::State) -> usize {
        state
            .iter()
            .zip(self.ends)
            .map(|(start, end)| (*start - *end).manhattan())
            .max()
            .unwrap_or(0)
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
        Ok(self
            .regions
            .iter()
            .map(|region| region.individual())
            .product())
    }

    fn part2(&self) -> Result<Self::Solution2> {
        Ok(self
            .regions
            .iter()
            .map(|region| region.broadcast())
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
