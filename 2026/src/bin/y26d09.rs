use std::fmt::Display;

use aoc::{problem::*, utils::*, *};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Obstruction,
    Damage,
    Vertical,
    Horizontal,
    CornerSE,
    CornerSW,
    CornerNE,
    CornerNW,
}

impl TryFrom<char> for Trace {
    type Error = AoCError;

    fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            '#' => Ok(Trace::Obstruction),
            '.' => Ok(Trace::Damage),
            '|' => Ok(Trace::Vertical),
            '-' => Ok(Trace::Horizontal),
            'F' => Ok(Trace::CornerSE),
            '7' => Ok(Trace::CornerSW),
            'L' => Ok(Trace::CornerNE),
            'J' => Ok(Trace::CornerNW),
            c => Err(AoCError::UnexpectedCharacter(c)),
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trace::Obstruction => write!(f, "#"),
            Trace::Damage => write!(f, "."),
            Trace::Vertical => write!(f, "|"),
            Trace::Horizontal => write!(f, "-"),
            Trace::CornerSE => write!(f, "F"),
            Trace::CornerSW => write!(f, "7"),
            Trace::CornerNE => write!(f, "L"),
            Trace::CornerNW => write!(f, "J"),
        }
    }
}

impl Trace {
    fn print_time(&self) -> usize {
        match self {
            Trace::Obstruction => 0,
            Trace::Damage => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::CornerSE => 5,
            Trace::CornerSW => 7,
            Trace::CornerNE => 11,
            Trace::CornerNW => 13,
        }
    }

    fn connects(&self, dir: Direction) -> bool {
        //TODO
    }
}

trait PositionFactor {
    fn position_factor(&self) -> usize;
}

impl PositionFactor for Position {
    fn position_factor(&self) -> usize {
        (self.y + 1) + self.x * 1000
    }
}

#[derive(Debug, Clone)]
struct Pcb(Vec2d<Trace>);

impl Display for Pcb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Pcb {
    fn print_time(&self) -> usize {
        self.0
            .iter()
            .map(|(p, t)| p.position_factor() * t.print_time())
            .sum()
    }

    fn fix(&mut self) -> bool {
        let mut mods: Vec<(Position, Trace)> = vec![];

        for (p, &t) in self.0.iter() {
            if t == Trace::Damage {
                let north = self.0.get(p + Direction::North);
                let east = self.0.get(p + Direction::East);
                let south = self.0.get(p + Direction::South);
                let west = self.0.get(p + Direction::West);

                // TODO:

                if let Some(new) = new {
                    mods.push((p, new));
                }
            }
        }

        for (pos, item) in mods.iter() {
            self.0.set(*pos, *item).unwrap();
        }

        !mods.is_empty()
    }
}

struct Problem {
    pcb: Pcb,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = u64;

    const YEAR: u16 = 2026;
    const DAY: u8 = 9;

    fn parse(input: &str) -> Result<Self> {
        Ok(Problem {
            pcb: Pcb(input.parse()?),
        })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        let mut pcb = self.pcb.clone();

        while pcb.fix() {}

        println!("{pcb}");

        Ok(pcb.print_time())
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
    fn position_factor() -> Result<()> {
        let p1 = Position::new(0, 0);
        let p2 = Position::new(2, 25);

        assert_eq!(p1.position_factor(), 1);
        assert_eq!(p2.position_factor(), 2026);

        let input = r#"...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
...
..J"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.pcb.print_time(), 26338);

        Ok(())
    }

    #[test]
    fn examples1() -> Result<()> {
        let input = r#"F-7
|#|
L-J"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 50104);

        Ok(())
    }

    #[test]
    fn examples2() -> Result<()> {
        let input = r#"...#..
......
F...F.
L..7..
......
...#.."#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1853455);

        Ok(())
    }
}
