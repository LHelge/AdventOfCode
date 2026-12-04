use aoc::{problem::*, utils::*, *};
use rayon::prelude::*;
use std::{num::ParseIntError, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Operator {
    #[default]
    Add,
    Multiply,
    Concatenate,
}

#[derive(Debug)]
struct Equation {
    test: u64,
    operands: Vec<u64>,
}

impl Equation {
    fn test(&self, operators: &[Operator]) -> bool {
        if self.operands.len() != operators.len() + 1 {
            return false;
        }

        let mut operands = self.operands.iter();
        let first = *operands.next().unwrap();

        let result = operands
            .zip(operators.iter())
            .fold(first, |acc, (operand, operator)| match operator {
                Operator::Add => acc + operand,
                Operator::Multiply => acc * operand,
                Operator::Concatenate => {
                    let mut str = acc.to_string();
                    str.push_str(&operand.to_string());
                    str.parse().unwrap()
                }
            });

        result == self.test
    }
}

impl FromStr for Equation {
    type Err = AoCError;

    fn from_str(s: &str) -> Result<Self> {
        let (test, operands) = s.split_once(": ").ok_or(AoCError::BadInput)?;

        let test = test.parse()?;
        let operands = operands
            .split_whitespace()
            .map(|f| f.parse())
            .collect::<std::result::Result<Vec<u64>, ParseIntError>>()?;

        Ok(Equation { test, operands })
    }
}

struct Problem {
    equations: Vec<Equation>,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2024;
    const DAY: u8 = 7;

    fn parse(input: &str) -> Result<Self> {
        let equations = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<Equation>>>()?;

        Ok(Self { equations })
    }

    fn part1(&self) -> Result<u64> {
        let operators = [Operator::Add, Operator::Multiply];

        Ok(self
            .equations
            .par_iter()
            .filter(|eq| {
                operators
                    .multiset(eq.operands.len() - 1)
                    .any(|o| eq.test(&o))
            })
            .map(|eq| eq.test)
            .sum())
    }

    fn part2(&self) -> Result<u64> {
        let operators = [Operator::Add, Operator::Multiply, Operator::Concatenate];

        Ok(self
            .equations
            .par_iter()
            .filter(|eq| {
                operators
                    .multiset(eq.operands.len() - 1)
                    .any(|o| eq.test(&o))
            })
            .map(|eq| eq.test)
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
    fn examples() -> Result<()> {
        let input = r#"190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 3749);
        assert_eq!(problem.part2()?, 11387);

        Ok(())
    }
}
