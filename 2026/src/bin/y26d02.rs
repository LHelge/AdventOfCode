use aoc::{problem::*, *};
use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = AoCError;

    fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            c => Err(AoCError::UnexpectedCharacter(c)),
        }
    }
}

impl Waypoint {
    fn distance_to(&self, other: &Waypoint) -> usize {
        let s = *self as usize;
        let mut o = *other as usize;

        if s >= o {
            o += 6;
        }

        o - s
    }
}

struct Problem {
    waypoints: Vec<Waypoint>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2026;
    const DAY: u8 = 2;

    fn parse(input: &str) -> Result<Self> {
        let mut waypoints: Vec<Waypoint> = input
            .trim()
            .chars()
            .map(|w| w.try_into().unwrap())
            .collect();

        waypoints.insert(0, Waypoint::Red);

        Ok(Self { waypoints })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        Ok(self
            .waypoints
            .iter()
            .array_windows::<2>()
            .map(|[w1, w2]| w1.distance_to(w2))
            .sum())
    }
    fn part2(&self) -> Result<Self::Solution2> {
        let mut waypoints = self.waypoints.clone();
        waypoints.sort_by_key(|w| match w {
            Waypoint::Red => 1,
            Waypoint::Violet => 2,
            Waypoint::Blue => 3,
            Waypoint::Green => 4,
            Waypoint::Yellow => 5,
            Waypoint::Orange => 6,
        });

        Ok(waypoints
            .iter()
            .array_windows::<2>()
            .map(|[w1, w2]| w1.distance_to(w2))
            .sum())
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
        let input = "roygbv";
        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 11);

        let input = "vbgyor";
        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 30);

        let input = "vvvvvv";
        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 35);

        Ok(())
    }

    #[test]
    fn examples2() -> Result<()> {
        let input = "vrvbvg";
        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 33);

        let input = "groovyyoyo";
        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 55);

        let input = "roygbvroygbvroygbv";
        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 103);

        Ok(())
    }
}
