use aoc::{problem::*, *};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, space1, u64},
    multi::separated_list1,
    sequence::{delimited, separated_pair},
};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn append(input: &str) -> IResult<&str, Button> {
    let (input, value) = delimited(char('['), u64, char(']')).parse(input)?;

    Ok((input, Button::Append(value)))
}

fn multiply(input: &str) -> IResult<&str, Button> {
    let (input, value) = delimited(tag("[*"), u64, char(']')).parse(input)?;

    Ok((input, Button::Multiply(value)))
}

fn divide(input: &str) -> IResult<&str, Button> {
    let (input, value) = delimited(tag("[/"), u64, char(']')).parse(input)?;

    Ok((input, Button::Divide(value)))
}

fn replace(input: &str) -> IResult<&str, Button> {
    let (input, (v1, v2)) =
        delimited(char('['), separated_pair(u64, tag("->"), u64), char(']')).parse(input)?;

    Ok((input, Button::Replace(v1, v2)))
}

fn octal(input: &str) -> IResult<&str, Button> {
    let (input, _) = tag("[oct]").parse(input)?;

    Ok((input, Button::Octal))
}

fn backspace(input: &str) -> IResult<&str, Button> {
    let (input, _) = tag("[bksp]").parse(input)?;

    Ok((input, Button::Backspace))
}

#[derive(Debug, Clone, Copy)]
struct Microwave(u64);

impl Microwave {
    fn push(&mut self, button: Button) {
        self.0 = self.internal_push(button);
    }

    fn safe_push(&mut self, button: Button) {
        let new = self.internal_push(button);

        if new < 10000 {
            self.0 = new;
        }
    }

    fn internal_push(&self, button: Button) -> u64 {
        match button {
            Button::Append(value) => self.append(value),
            Button::Multiply(value) => self.multiply(value),
            Button::Divide(value) => self.divide(value),
            Button::Replace(v1, v2) => self.replace(v1, v2),
            Button::Octal => self.octal(),
            Button::Backspace => self.backspace(),
        }
    }

    fn append(&self, value: u64) -> u64 {
        self.0 * 10 + value
    }

    fn multiply(&self, value: u64) -> u64 {
        self.0 * value
    }

    fn divide(&self, value: u64) -> u64 {
        self.0 / value
    }

    fn replace(&self, v1: u64, v2: u64) -> u64 {
        let v1 = char::from_digit(v1 as u32, 10).unwrap();
        let v2 = char::from_digit(v2 as u32, 10).unwrap();

        self.0
            .to_string()
            .replace(v1, &v2.to_string())
            .parse()
            .unwrap()
    }

    fn octal(&self) -> u64 {
        format!("{:o}", self.0).parse().unwrap()
    }

    fn backspace(&self) -> u64 {
        self.0 / 10
    }
}

struct Problem {
    buttons: Vec<Button>,
}

impl Problem {
    fn press_buttons(&self, micro: Microwave, results: &mut HashSet<u64>, times: usize) {
        if times == 0 {
            return;
        }

        for b in self.buttons.iter() {
            let mut next = micro;
            next.push(*b);
            results.insert(next.0);

            self.press_buttons(next, results, times - 1);
        }
    }

    fn mash_buttons(&self, micro: Microwave, results: &mut HashSet<u64>) {
        if results.insert(micro.0) {
            for b in self.buttons.iter() {
                let mut next = micro;
                next.safe_push(*b);
                self.mash_buttons(next, results);
            }
        }
    }
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2026;
    const DAY: u8 = 5;

    fn parse(input: &str) -> Result<Self> {
        let (_, buttons) = separated_list1(
            space1,
            alt((append, multiply, divide, replace, octal, backspace)),
        )
        .parse(input)
        .unwrap();

        Ok(Problem { buttons })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        let mut results = HashSet::new();
        let micro = Microwave(0);

        self.press_buttons(micro, &mut results, 3);

        Ok(results.iter().sum())
    }

    fn part2(&self) -> Result<Self::Solution2> {
        let mut results = HashSet::new();
        let micro = Microwave(0);

        self.mash_buttons(micro, &mut results);

        Ok(results.iter().sum())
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
        let problem = Problem::parse("[9] [*9] [/2] [1->9] [oct] [bksp]")?;
        assert_eq!(problem.part1()?, 4268);
        assert_eq!(problem.part2()?, 35332647);

        Ok(())
    }
}
