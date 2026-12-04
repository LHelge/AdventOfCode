use aoc::{problem::*, *};
use nom::{
    Finish, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::anychar,
    multi::{many_till, many1},
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    Multiply(u64, u64),
    Do,
    Dont,
}

fn instruction(input: &str) -> IResult<&str, Instruction> {
    alt((mul_instruction, do_instruction, dont_instruction)).parse(input)
}

fn mul_instruction(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("mul")(input)?;
    let (input, _) = tag("(")(input)?;
    let (input, a) = nom::character::complete::u64(input)?;
    let (input, _) = tag(",")(input)?;
    let (input, b) = nom::character::complete::u64(input)?;
    let (input, _) = tag(")")(input)?;
    Ok((input, Instruction::Multiply(a, b)))
}

fn do_instruction(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("do()")(input)?;
    Ok((input, Instruction::Do))
}

fn dont_instruction(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("don't()")(input)?;
    Ok((input, Instruction::Dont))
}

struct Problem {
    instructions: Vec<Instruction>,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2024;
    const DAY: u8 = 3;

    fn parse(input: &str) -> Result<Self> {
        let (_, instructions) = many1(many_till(anychar, instruction).map(|(_, i)| i))
            .parse(input)
            .finish()?;

        Ok(Self { instructions })
    }

    fn part1(&self) -> Result<u64> {
        Ok(self
            .instructions
            .iter()
            .filter_map(|i| match i {
                Instruction::Multiply(a, b) => Some(a * b),
                _ => None,
            })
            .sum())
    }

    fn part2(&self) -> Result<u64> {
        Ok(self
            .instructions
            .iter()
            .fold((true, 0), |(do_mul, acc), i| match (do_mul, i) {
                (true, Instruction::Multiply(a, b)) => (do_mul, acc + a * b),
                (_, Instruction::Do) => (true, acc),
                (_, Instruction::Dont) => (false, acc),
                _ => (do_mul, acc),
            })
            .1)
    }
}

fn main() -> Result<()> {
    Problem::run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nom::multi::many1;

    #[test]
    fn example1() -> Result<()> {
        let input = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 161);

        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let input = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part2()?, 48);

        Ok(())
    }

    #[test]
    fn nom_parser() {
        let input = "mul(2,4)";
        let result = mul_instruction(input);
        assert_eq!(result, Ok(("", Instruction::Multiply(2, 4))));

        let input = "do()";
        let result = do_instruction(input);
        assert_eq!(result, Ok(("", Instruction::Do)));

        let input = "don't()";
        let result = dont_instruction(input);
        assert_eq!(result, Ok(("", Instruction::Dont)));

        let input = "mul(2,4)do()don't()";
        let result = many1(instruction).parse(input);
        assert_eq!(
            result,
            Ok((
                "",
                vec![
                    Instruction::Multiply(2, 4),
                    Instruction::Do,
                    Instruction::Dont
                ]
            ))
        );
    }
}
