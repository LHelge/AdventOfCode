use aoc::{problem::*, utils::*, *};
use strum::IntoEnumIterator;

trait Xmas {
    fn get_word(&self, position: Position, direction: Direction) -> Option<[char; 4]>;
    fn get_x(&self, position: Position) -> Option<([char; 3], [char; 3])>;
}

impl Xmas for Vec2d<char> {
    fn get_word(&self, position: Position, direction: Direction) -> Option<[char; 4]> {
        let mut word = [char::default(); 4];

        let dist = Distance::from(direction);

        for (i, c) in word.iter_mut().enumerate() {
            *c = *self.get(position + dist * i)?;
        }

        Some(word)
    }

    fn get_x(&self, position: Position) -> Option<([char; 3], [char; 3])> {
        let mut w1 = [char::default(); 3];
        let mut w2 = [char::default(); 3];

        w1[0] = *self.get(position + Direction::NorthWest)?;
        w1[1] = *self.get(position)?;
        w1[2] = *self.get(position + Direction::SouthEast)?;

        w2[0] = *self.get(position + Direction::NorthEast)?;
        w2[1] = w1[1];
        w2[2] = *self.get(position + Direction::SouthWest)?;

        Some((w1, w2))
    }
}

struct Problem {
    grid: Vec2d<char>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2024;
    const DAY: u8 = 4;

    fn parse(input: &str) -> Result<Self> {
        let data: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

        Ok(Self {
            grid: Vec2d::new(data)?,
        })
    }

    fn part1(&self) -> Result<usize> {
        let mut result = 0;

        for pos in self.grid.size().iter() {
            if self.grid.get(pos).is_some_and(|&c| c == 'X') {
                result += Direction::iter()
                    .filter(|&dir| {
                        matches!(self.grid.get_word(pos, dir), Some(['X', 'M', 'A', 'S']))
                    })
                    .count();
            }
        }

        Ok(result)
    }

    fn part2(&self) -> Result<usize> {
        let mut result = 0;

        for pos in self.grid.size().iter() {
            if self.grid.get(pos).is_some_and(|&c| c == 'A') {
                result += match self.grid.get_x(pos) {
                    Some((['M', 'A', 'S'], ['M', 'A', 'S'])) => 1,
                    Some((['M', 'A', 'S'], ['S', 'A', 'M'])) => 1,
                    Some((['S', 'A', 'M'], ['M', 'A', 'S'])) => 1,
                    Some((['S', 'A', 'M'], ['S', 'A', 'M'])) => 1,
                    _ => 0,
                }
            }
        }

        Ok(result)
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
        let input = r#"MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 18);
        assert_eq!(problem.part2()?, 9);

        Ok(())
    }
}
