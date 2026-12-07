use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use aoc::{problem::*, utils::*, *};

#[derive(Debug, Clone)]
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
    locations: HashMap<String, Vec<Location>>,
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

        let pos = self
            .absolute(id)
            .or_else(|| self.relative(id, visited))
            .or_else(|| self.between(id, visited))
            .or_else(|| self.inverse_relative(id, visited))
            .or_else(|| self.extrapolate_between(id, visited));

        visited.remove(id);
        pos
    }

    fn absolute(&self, id: &str) -> Option<Position> {
        self.locations.get(id)?.iter().find_map(|loc| match loc {
            Location::Absolute(p) => Some(*p),
            _ => None,
        })
    }

    fn relative(&self, id: &str, visited: &mut HashSet<String>) -> Option<Position> {
        self.locations.get(id)?.iter().find_map(|loc| match loc {
            Location::Relative(other_id, d) => {
                let other = self.resolve(other_id, visited)?;
                Some(other + *d)
            }
            _ => None,
        })
    }

    fn between(&self, id: &str, visited: &mut HashSet<String>) -> Option<Position> {
        self.locations.get(id)?.iter().find_map(|loc| match loc {
            Location::Between(id1, id2) => {
                let p1 = self.resolve(id1, visited)?;
                let p2 = self.resolve(id2, visited)?;
                Some(p1 + (p2 - p1) / 2)
            }
            _ => None,
        })
    }

    fn statements(&self) -> impl Iterator<Item = (&str, &Location)> + '_ {
        self.locations
            .iter()
            .flat_map(|(subject, locs)| locs.iter().map(move |loc| (subject.as_str(), loc)))
    }

    // "S is d from id"  ->  id = S - d
    fn inverse_relative(&self, id: &str, visited: &mut HashSet<String>) -> Option<Position> {
        self.statements().find_map(|(subject, loc)| match loc {
            Location::Relative(base, d) if base == id => Some(self.resolve(subject, visited)? - *d),
            _ => None,
        })
    }

    // "M is between id and O"  ->  id = M + (M - O)
    fn extrapolate_between(&self, id: &str, visited: &mut HashSet<String>) -> Option<Position> {
        self.statements().find_map(|(mid_id, loc)| {
            let other = match loc {
                Location::Between(a, b) if a == id => b,
                Location::Between(a, b) if b == id => a,
                _ => return None,
            };

            let mid = self.resolve(mid_id, visited)?;
            let o = self.resolve(other, visited)?;

            Some(mid + (mid - o))
        })
    }
}

impl AoCProblem for Problem {
    type Solution1 = String;
    type Solution2 = String;

    const YEAR: u16 = 2026;
    const DAY: u8 = 7;

    fn parse(input: &str) -> Result<Self> {
        let mut locations: HashMap<String, Vec<Location>> = HashMap::new();

        for line in input.lines() {
            let (id, location) = line.split_once(" is ").unwrap();

            let entry = locations.entry(id.to_owned()).or_default();
            entry.push(location.parse()?);
        }

        Ok(Problem { locations })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        Ok(self
            .get_position("SHOVEL")
            .ok_or(AoCError::BadInput)?
            .to_string())
    }

    fn part2(&self) -> Result<Self::Solution2> {
        Ok(self.get_position("X").unwrap().to_string())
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
