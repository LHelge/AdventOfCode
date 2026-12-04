use aoc::{problem::*, utils::*, *};
use itertools::Itertools;
use std::{collections::HashSet, fmt::Display};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
enum MapPoint {
    #[default]
    Empty,
    Antenna(char),
}

impl Display for MapPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MapPoint::Empty => write!(f, "."),
            MapPoint::Antenna(c) => write!(f, "{}", c),
        }
    }
}

impl From<char> for MapPoint {
    fn from(value: char) -> Self {
        match value {
            '.' => MapPoint::Empty,
            c => MapPoint::Antenna(c),
        }
    }
}

struct Problem {
    map: Vec2d<MapPoint>,
    unique: HashSet<MapPoint>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2024;
    const DAY: u8 = 8;

    fn parse(input: &str) -> Result<Self> {
        let data = input
            .lines()
            .map(|line| line.chars().map(MapPoint::from).collect())
            .collect();
        let map = Vec2d::new(data)?;

        let unique: HashSet<MapPoint> = map
            .iter()
            .filter_map(|(_, point)| match point {
                MapPoint::Antenna(_) => Some(*point),
                _ => None,
            })
            .collect();

        Ok(Self { map, unique })
    }

    fn part1(&self) -> Result<usize> {
        let mut antinodes: HashSet<Position> = HashSet::new();

        for frequency in self.unique.iter() {
            for comb in self
                .map
                .iter()
                .filter(|(_, f)| f == &frequency)
                .combinations(2)
            {
                let (a, b) = (comb[0].0, comb[1].0);
                let distance = a - b;

                let anti_a = a + distance;
                let anti_b = b - distance;

                if self.map.size().contains(anti_a) {
                    antinodes.insert(anti_a);
                }
                if self.map.size().contains(anti_b) {
                    antinodes.insert(anti_b);
                }
            }
        }

        Ok(antinodes.len())
    }

    fn part2(&self) -> Result<usize> {
        let mut antinodes: HashSet<Position> = HashSet::new();

        for frequency in self.unique.iter() {
            for comb in self
                .map
                .iter()
                .filter(|(_, f)| f == &frequency)
                .combinations(2)
            {
                let (a, b) = (comb[0].0, comb[1].0);
                let distance = a - b;

                // Antennas are included
                let mut anti_a = a;
                while self.map.size().contains(anti_a) {
                    antinodes.insert(anti_a);
                    anti_a = anti_a + distance;
                }

                let mut anti_b = b;
                while self.map.size().contains(anti_b) {
                    antinodes.insert(anti_b);
                    anti_b = anti_b - distance;
                }
            }
        }

        Ok(antinodes.len())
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
        let input = r#"............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 14);
        assert_eq!(problem.part2()?, 34);

        Ok(())
    }
}
