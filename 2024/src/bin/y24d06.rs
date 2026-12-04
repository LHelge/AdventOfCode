use aoc::{problem::*, utils::*, *};
use rayon::prelude::*;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
enum MapPoint {
    Empty,
    Guard,
    Visited,
    Obstruction,
}

impl TryFrom<char> for MapPoint {
    type Error = AoCError;

    fn try_from(value: char) -> Result<Self> {
        match value {
            '.' => Ok(MapPoint::Empty),
            '^' => Ok(MapPoint::Guard),
            '#' => Ok(MapPoint::Obstruction),
            _ => Err(AoCError::BadInput),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Guard {
    position: Position,
    direction: Direction,
}

#[derive(Debug, Clone)]
struct Map {
    map: Vec2d<MapPoint>,
    guard: Guard,
}

impl Map {
    fn move_guard(&mut self) -> Result<()> {
        let mut new_position = self.guard.position + self.guard.direction;

        while matches!(self.map.get(new_position), Some(MapPoint::Obstruction)) {
            self.guard.direction = self.guard.direction.turn_cv().turn_cv();
            new_position = self.guard.position + self.guard.direction;
        }

        self.guard.position = new_position;
        self.map.set(new_position, MapPoint::Visited)?;

        Ok(())
    }
}

struct Problem {
    map: Map,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2024;
    const DAY: u8 = 6;

    fn parse(input: &str) -> Result<Self> {
        let data = input
            .lines()
            .map(|l| l.chars().map(|c| c.try_into()).collect())
            .collect::<Result<Vec<Vec<MapPoint>>>>()?;
        let mut map = Vec2d::new(data)?;

        if let Some((position, _)) = map.find(&MapPoint::Guard) {
            let guard = Guard {
                position,
                direction: Direction::North,
            };

            map.set(position, MapPoint::Visited)?;

            Ok(Self {
                map: Map { map, guard },
            })
        } else {
            Err(AoCError::BadInput)
        }
    }

    fn part1(&self) -> Result<usize> {
        let mut data = self.map.clone();

        while data.move_guard().is_ok() {}

        Ok(data
            .map
            .flatten()
            .filter(|&p| *p == MapPoint::Visited)
            .count())
    }

    fn part2(&self) -> Result<usize> {
        let data = &self.map;

        // Brute force through all possible new obstructions
        let task2 = data
            .map
            .size()
            .iter()
            .collect::<Vec<Position>>()
            .par_iter()
            .filter(|&pos| {
                // Skip if there's already an obstruction
                if matches!(data.map.get(*pos), Some(MapPoint::Obstruction)) {
                    return false;
                }

                let mut data = data.clone();
                data.map.set(*pos, MapPoint::Obstruction).ok();

                let mut visited: HashSet<Guard> = HashSet::new();

                while data.move_guard().is_ok() {
                    if !visited.insert(data.guard) {
                        return true;
                    }
                }

                false
            })
            .count();

        Ok(task2)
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
        let input = r#"....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#..."#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 41);
        assert_eq!(problem.part2()?, 6);

        Ok(())
    }
}
