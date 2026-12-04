use aoc::{problem::*, utils::*, *};
use strum::IntoEnumIterator;

struct Problem {
    rolls: Vec2d<bool>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2025;
    const DAY: u8 = 4;

    fn parse(input: &str) -> Result<Self> {
        let rolls = input
            .lines()
            .map(|line| line.chars().map(|roll| roll == '@').collect())
            .collect();

        Ok(Self {
            rolls: Vec2d::new(rolls)?,
        })
    }

    fn part1(&self) -> Result<usize> {
        Ok(self
            .rolls
            .iter()
            .filter(|(pos, roll)| {
                if !**roll {
                    return false;
                }

                Direction::iter()
                    .filter(|&dir| {
                        let pos = *pos + dir;
                        self.rolls.get(pos).is_some_and(|roll| *roll)
                    })
                    .count()
                    < 4
            })
            .count())
    }

    fn part2(&self) -> Result<usize> {
        let mut warehouse = self.rolls.clone();
        let mut removed = 0;

        loop {
            let removable: Vec<Position> = warehouse
                .iter()
                .filter_map(|(pos, roll)| {
                    if !*roll {
                        return None;
                    }

                    if Direction::iter()
                        .filter(|&dir| {
                            let pos = pos + dir;
                            warehouse.get(pos).is_some_and(|roll| *roll)
                        })
                        .count()
                        < 4
                    {
                        Some(pos)
                    } else {
                        None
                    }
                })
                .collect();

            if removable.is_empty() {
                break;
            }
            removed += removable.len();

            for pos in removable {
                _ = warehouse.set(pos, false);
            }
        }

        Ok(removed)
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
        let input = r#"..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 13);
        assert_eq!(problem.part2()?, 43);

        Ok(())
    }
}
