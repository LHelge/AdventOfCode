use aoc::{problem::*, utils::*, *};
use std::{ops::RangeInclusive, str::FromStr};

#[derive(Debug, Clone)]
struct IdRange(RangeInclusive<u64>);

impl FromStr for IdRange {
    type Err = AoCError;

    fn from_str(s: &str) -> Result<Self> {
        let (start, end) = s.split_once('-').ok_or(AoCError::BadInput)?;

        Ok(IdRange(RangeInclusive::new(start.parse()?, end.parse()?)))
    }
}

impl IdRange {
    fn merge(self, other: IdRange) -> Result<IdRange> {
        if !self.overlaps(&other) {
            Err(AoCError::BadInput)?;
        }

        let start = *self.0.start().min(other.0.start());
        let end = *self.0.end().max(other.0.end());

        Ok(IdRange(start..=end))
    }

    fn overlaps(&self, other: &IdRange) -> bool {
        self.0.contains(other.0.start())
            || self.0.contains(other.0.end())
            || other.0.contains(self.0.start())
            || other.0.contains(self.0.end())
    }

    fn contains(&self, id: &u64) -> bool {
        self.0.contains(id)
    }

    fn len(&self) -> usize {
        self.0.start().abs_diff(*self.0.end()) as usize + 1
    }
}

#[derive(Debug)]
struct IdDatabase(Vec<IdRange>);

impl IdDatabase {
    fn new() -> Self {
        IdDatabase(Vec::new())
    }

    fn insert(&mut self, range: IdRange) -> Result<()> {
        if let Some(index) = self.0.iter().position(|r| range.overlaps(r)) {
            let found = self.0.swap_remove(index);
            self.insert(found.merge(range)?)
        } else {
            self.0.push(range);
            Ok(())
        }
    }

    fn len(&self) -> usize {
        self.0.iter().map(|r| r.len()).sum()
    }

    fn contains(&self, id: &u64) -> bool {
        self.0.iter().any(|r| r.contains(id))
    }
}

struct Problem {
    db: IdDatabase,
    ids: Vec<u64>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2025;
    const DAY: u8 = 5;

    fn parse(input: &str) -> Result<Self> {
        let (ranges, ids) = input.split_once("\n\n").ok_or(AoCError::BadInput)?;

        let mut db = IdDatabase::new();
        for range in ranges.parse_lines()? {
            db.insert(range)?;
        }

        let ids = ids.parse_lines()?;
        Ok(Self { db, ids })
    }

    fn part1(&self) -> Result<usize> {
        Ok(self.ids.iter().filter(|id| self.db.contains(id)).count())
    }

    fn part2(&self) -> Result<usize> {
        Ok(self.db.len())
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
        let input = r#"3-5
10-14
16-20
12-18

1
5
8
11
17
32"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 3);
        assert_eq!(problem.part2()?, 14);

        Ok(())
    }
}
