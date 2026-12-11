use aoc::{problem::*, utils::Parser, *};
use std::{fmt::Display, str::FromStr};

#[derive(Debug, Clone, Copy)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl FromStr for Condition {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        if let Some((_, less)) = s.split_once(" < ") {
            Ok(Self::LessThan(less.parse()?))
        } else if let Some((_, greater)) = s.split_once(" > ") {
            Ok(Self::GreaterThan(greater.parse()?))
        } else {
            Err(AoCError::BadInput)
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::GreaterThan(c) => write!(f, "acc > {c}"),
            Condition::LessThan(c) => write!(f, "acc < {c}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(i64),
    SubAcc(i64),
    SubConst(i64),
}

impl FromStr for Operation {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let mut parts = s.split_whitespace();

        let op1 = parts.next().ok_or(AoCError::BadInput)?;
        let sign = parts.next().ok_or(AoCError::BadInput)?;
        let op2 = parts.next().ok_or(AoCError::BadInput)?;

        match (op1, sign, op2) {
            ("acc", "+", c) => Ok(Self::Add(c.parse()?)),
            (c, "+", "acc") => Ok(Self::Add(c.parse()?)),
            ("acc", "-", c) => Ok(Self::SubConst(c.parse()?)),
            (c, "-", "acc") => Ok(Self::SubAcc(c.parse()?)),
            _ => Err(AoCError::BadInput),
        }
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::Add(c) => write!(f, "acc + {c}"),
            Operation::SubAcc(c) => write!(f, "{c} - acc"),
            Operation::SubConst(c) => write!(f, "acc - {c}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    op: Operation,
    cond: Option<Condition>,
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(cond) = self.cond {
            write!(f, "acc = {} if {}", self.op, cond)
        } else {
            write!(f, "acc = {}", self.op)
        }
    }
}

impl FromStr for Instruction {
    type Err = AoCError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let inst = s.strip_prefix("acc = ").ok_or(AoCError::BadInput)?;

        Ok(if let Some((op, cond)) = inst.split_once(" if ") {
            Self {
                op: op.parse()?,
                cond: Some(cond.parse()?),
            }
        } else {
            Self {
                op: inst.parse()?,
                cond: None,
            }
        })
    }
}

impl Instruction {
    fn exec(&self, acc: i64) -> i64 {
        match self.cond {
            Some(Condition::LessThan(c)) if acc >= c => return acc,
            Some(Condition::GreaterThan(c)) if acc <= c => return acc,
            _ => (),
        }

        match self.op {
            Operation::Add(c) => acc + c,
            Operation::SubAcc(c) => c - acc,
            Operation::SubConst(c) => acc - c,
        }
    }
}

struct Problem {
    instructions: Vec<Instruction>,
}

impl AoCProblem for Problem {
    type Solution1 = i64;
    type Solution2 = u64;

    const YEAR: u16 = 2026;
    const DAY: u8 = 11;

    fn parse(input: &str) -> Result<Self> {
        let instructions = input.parse_lines()?;

        for i in instructions.iter() {
            println!("{i}");
        }

        Ok(Problem { instructions })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        let mut acc = 2026;

        for instr in self.instructions.iter() {
            acc = instr.exec(acc);
        }

        Ok(acc)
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
    fn examples() -> Result<()> {
        let input = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 3545);
        assert_eq!(problem.part2()?, 40);

        Ok(())
    }
}
