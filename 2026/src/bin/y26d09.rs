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
            Trace::Obstruction => write!(f, "█"),
            Trace::Damage => write!(f, "░"),
            Trace::Vertical => write!(f, "│"),
            Trace::Horizontal => write!(f, "─"),
            Trace::CornerSE => write!(f, "╭"),
            Trace::CornerSW => write!(f, "╮"),
            Trace::CornerNE => write!(f, "╰"),
            Trace::CornerNW => write!(f, "╯"),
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

    /// Known connect -> Some(true)
    /// Known not connect => Some(false)
    /// Unknown -> None
    fn connects(&self, dir: Direction) -> Option<bool> {
        match (self, dir) {
            // Vertical
            (Trace::Vertical, Direction::North) => Some(true),
            (Trace::Vertical, Direction::South) => Some(true),
            (Trace::Vertical, Direction::East) => Some(false),
            (Trace::Vertical, Direction::West) => Some(false),

            // Horizontal
            (Trace::Horizontal, Direction::East) => Some(true),
            (Trace::Horizontal, Direction::West) => Some(true),
            (Trace::Horizontal, Direction::North) => Some(false),
            (Trace::Horizontal, Direction::South) => Some(false),

            // Corner South East
            (Trace::CornerSE, Direction::South) => Some(true),
            (Trace::CornerSE, Direction::East) => Some(true),
            (Trace::CornerSE, Direction::North) => Some(false),
            (Trace::CornerSE, Direction::West) => Some(false),

            // Corner South West
            (Trace::CornerSW, Direction::South) => Some(true),
            (Trace::CornerSW, Direction::West) => Some(true),
            (Trace::CornerSW, Direction::North) => Some(false),
            (Trace::CornerSW, Direction::East) => Some(false),

            (Trace::CornerNE, Direction::North) => Some(true),
            (Trace::CornerNE, Direction::East) => Some(true),
            (Trace::CornerNE, Direction::South) => Some(false),
            (Trace::CornerNE, Direction::West) => Some(false),

            (Trace::CornerNW, Direction::North) => Some(true),
            (Trace::CornerNW, Direction::West) => Some(true),
            (Trace::CornerNW, Direction::South) => Some(false),
            (Trace::CornerNW, Direction::East) => Some(false),

            (Trace::Obstruction, _) => Some(false),
            _ => None,
        }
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

    fn fix(&mut self) {
        loop {
            let mut mods: Vec<(Position, Trace)> = vec![];

            for (p, &t) in self.0.iter() {
                if t == Trace::Damage {
                    // Check lllblocks around
                    // Outside == Some(false)
                    // Inside (connects) = Some(true)
                    // Inside (not connects) => Some(false),
                    // Inside (unknown) => None
                    let north = if let Some(t) = self.0.get(p + Direction::North) {
                        t.connects(Direction::South)
                    } else {
                        Some(false)
                    };

                    let east = if let Some(t) = self.0.get(p + Direction::East) {
                        t.connects(Direction::West)
                    } else {
                        Some(false)
                    };

                    let south = if let Some(t) = self.0.get(p + Direction::South) {
                        t.connects(Direction::North)
                    } else {
                        Some(false)
                    };

                    let west = if let Some(t) = self.0.get(p + Direction::West) {
                        t.connects(Direction::East)
                    } else {
                        Some(false)
                    };

                    //println!("{p}: {north:?}, {east:?}, {south:?}, {west:?}");

                    let new = match (north, east, south, west) {
                        (_, _, Some(false), Some(false)) => Some(Trace::CornerNE),
                        (Some(false), _, _, Some(false)) => Some(Trace::CornerSE),
                        (Some(false), Some(false), _, _) => Some(Trace::CornerSW),
                        (_, Some(false), Some(false), _) => Some(Trace::CornerNW),

                        (Some(true), Some(true), _, _) => Some(Trace::CornerNE),
                        (_, Some(true), Some(true), _) => Some(Trace::CornerSE),
                        (_, _, Some(true), Some(true)) => Some(Trace::CornerSW),
                        (Some(true), _, _, Some(true)) => Some(Trace::CornerNW),

                        (Some(true), _, Some(true), _) => Some(Trace::Vertical),
                        (_, Some(false), _, Some(false)) => Some(Trace::Vertical),

                        (_, Some(true), _, Some(true)) => Some(Trace::Horizontal),
                        (Some(false), _, Some(false), _) => Some(Trace::Horizontal),

                        _ => None,
                    };

                    if let Some(new) = new {
                        mods.push((p, new));
                    }
                }
            }

            for (pos, item) in mods.iter() {
                self.0.set(*pos, *item).unwrap();
            }

            if mods.is_empty() {
                break;
            }
        }
    }

    fn fill(&mut self) {
        println!("{}", self.0);
        self.fix();
        println!("{}", self.0);
    }
}

struct Problem {
    pcb: Pcb,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2026;
    const DAY: u8 = 9;

    fn parse(input: &str) -> Result<Self> {
        Ok(Problem {
            pcb: Pcb(input.parse()?),
        })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        let mut pcb = self.pcb.clone();

        pcb.fix();

        Ok(pcb.print_time())
    }

    fn part2(&self) -> Result<Self::Solution2> {
        let mut pcb = self.pcb.clone();

        pcb.fill();

        Ok(pcb.print_time())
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
        assert_eq!(problem.part1()?, 290521);
        assert_eq!(problem.part2()?, 662985);

        Ok(())
    }

    #[test]
    fn examples3() -> Result<()> {
        let input = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1853455);
        assert_eq!(problem.part2()?, 2663193);
        Ok(())
    }
}
