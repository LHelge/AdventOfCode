use aoc::{problem::*, utils::*, *};
use nalgebra::DMatrix;
use std::{collections::HashMap, str::FromStr};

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

struct Statement {
    subject: String,
    location: Location,
}

impl FromStr for Statement {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let (subject, location) = s.split_once(" is ").ok_or(AoCError::BadInput)?;
        let subject = subject.to_owned();
        let location = location.parse()?;

        Ok(Statement { subject, location })
    }
}

struct Cols<'a>(HashMap<&'a str, usize>);

impl<'a> Cols<'a> {
    fn build(statements: &'a [Statement]) -> Self {
        let mut cols = Cols(HashMap::new());

        for statement in statements {
            cols.insert(&statement.subject);

            match &statement.location {
                Location::Between(a, b) => {
                    cols.insert(a);
                    cols.insert(b);
                }
                Location::Relative(a, _) => {
                    cols.insert(a);
                }
                Location::Absolute(_) => (),
            }
        }

        cols
    }

    fn insert(&mut self, id: &'a str) {
        let next = self.0.len();
        self.0.entry(id).or_insert(next);
    }

    fn get(&self, id: &str) -> Option<usize> {
        self.0.get(id).copied()
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

struct Problem {
    statements: Vec<Statement>,
}

impl Problem {
    fn get_position(&self, id: &str) -> Option<Position> {
        let cols = Cols::build(&self.statements);

        let mut a = DMatrix::<f64>::zeros(self.statements.len(), cols.len());
        let mut b = DMatrix::<f64>::zeros(self.statements.len(), 2);

        for (row, statement) in self.statements.iter().enumerate() {
            let s_col = cols.get(&statement.subject)?;

            match &statement.location {
                Location::Absolute(p) => {
                    a[(row, s_col)] += 1.0;
                    b[(row, 0)] = p.x as f64;
                    b[(row, 1)] = p.y as f64;
                }
                Location::Relative(o, d) => {
                    let o_col = cols.get(o)?;

                    a[(row, s_col)] += 1.0;
                    a[(row, o_col)] -= 1.0;
                    b[(row, 0)] = d.dx as f64;
                    b[(row, 1)] = d.dy as f64;
                }
                Location::Between(b1, b2) => {
                    let b1_col = cols.get(b1)?;
                    let b2_col = cols.get(b2)?;

                    a[(row, s_col)] += 2.0;
                    a[(row, b1_col)] -= 1.0;
                    a[(row, b2_col)] -= 1.0;
                }
            }
        }

        let svd = a.svd(true, true);
        let p = svd.solve(&b, 1e-6).ok()?;

        let col = cols.get(id)?;

        let pos = Position::new(p[(col, 0)].round() as usize, p[(col, 1)].round() as usize);

        Some(pos)
    }
}

impl AoCProblem for Problem {
    type Solution1 = String;
    type Solution2 = String;

    const YEAR: u16 = 2026;
    const DAY: u8 = 7;

    fn parse(input: &str) -> Result<Self> {
        let statements = input.parse_lines()?;

        Ok(Problem { statements })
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
