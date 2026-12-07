use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use aoc::{problem::*, utils::*, *};

enum Location {
    Absolute(Position),
    Between(String, String),
    Relative(String, Distance),
}

impl FromStr for Location {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        if let Some(s) = s.strip_prefix("at ") {
            let (x, y) = s.split_once(',').ok_or(AoCError::BadInput)?;

            Ok(Location::Absolute(Position::new(x.parse()?, y.parse()?)))
        } else if let Some(s) = s.strip_prefix("between ") {
            let (a, b) = s.split_once(" and ").ok_or(AoCError::BadInput)?;

            Ok(Location::Between(a.to_owned(), b.to_owned()))
        } else {
            let (dist, id) = s.split_once(" from ").ok_or(AoCError::BadInput)?;

            let (dx, dy) = dist.split_once(',').ok_or(AoCError::BadInput)?;

            Ok(Location::Relative(
                id.to_owned(),
                Distance::new(dx.parse()?, dy.parse()?),
            ))
        }
    }
}

struct Problem {
    locations: HashMap<String, Location>,
}

impl Problem {
    fn get_position(&self, id: &str) -> Option<Position> {
        let mut visited = HashSet::new();
        self.resolve(id, &mut visited)
    }

    fn resolve(&self, id: &str, visited: &mut HashSet<String>) -> Option<Position> {
        if !visited.insert(id.to_owned()) {
            return None;
        }

        match self.locations.get(id) {
            Some(Location::Absolute(p)) => Some(*p),
            Some(Location::Relative(id, distance)) => {
                let other = self.resolve(id, visited)?;
                Some(other + *distance)
            }
            Some(Location::Between(id1, id2)) => {
                let p1 = self.resolve(id1, visited)?;
                let p2 = self.resolve(id2, visited)?;
                let d = p2 - p1;

                Some(p1 + d / 2)
            }
            None => self
                .inverse_relative(id, visited)
                .or_else(|| self.extrapolate_between(id, visited)),
        }
    }

    fn inverse_relative(&self, id: &str, visited: &mut HashSet<String>) -> Option<Position> {
        if let Some((id_other, Location::Relative(_, d))) = self
            .locations
            .iter()
            .find(|(_, loc)| matches!(loc, Location::Relative(id_self, _) if id == id_self))
        {
            let p_other = self.resolve(id_other, visited)?;

            Some(p_other - *d)
        } else {
            None
        }
    }

    fn extrapolate_between(&self, id: &str, visited: &mut HashSet<String>) -> Option<Position> {
        let (mid_id, other) = self.locations.iter().find_map(|(m, loc)| match loc {
            Location::Between(a, b) if a == id => Some((m, b)),
            Location::Between(a, b) if b == id => Some((m, a)),
            _ => None,
        })?;
        let mid = self.resolve(mid_id, visited)?;
        let o = self.resolve(other, visited)?;
        Some(mid + (mid - o))
    }
}

impl AoCProblem for Problem {
    type Solution1 = String;
    type Solution2 = String;

    const YEAR: u16 = 2026;
    const DAY: u8 = 7;

    fn parse(input: &str) -> Result<Self> {
        let locations = input
            .lines()
            .map(|line| {
                let (id, location) = line.split_once(" is ").unwrap();

                (id.to_owned(), location.parse().unwrap())
            })
            .collect();

        Ok(Problem { locations })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        Ok(self
            .get_position("SHOVEL")
            .ok_or(AoCError::BadInput)?
            .to_string())
    }

    fn part2(&self) -> Result<Self::Solution2> {
        Ok(self
            .get_position("X")
            .ok_or(AoCError::BadInput)?
            .to_string())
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
        let input = r#"A is at 10606,13707
B is +17,-161 from A
R is +73,-48 from P
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
P is between X and D
SHOVEL is between F and C
R is between A and C
F is at 9960,13817
D is between E and B"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, "10185,13797");
        assert_eq!(problem.part2()?, "10369,13863");

        Ok(())
    }
}
