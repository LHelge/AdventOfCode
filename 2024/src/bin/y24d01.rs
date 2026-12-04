use aoc::{problem::*, *};

fn parse_line(line: &str) -> (u64, u64) {
    let (a, b) = line.split_once(' ').unwrap();
    (a.trim().parse().unwrap(), b.trim().parse().unwrap())
}

struct Problem {
    left: Vec<u64>,
    right: Vec<u64>,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2024;
    const DAY: u8 = 1;

    fn parse(input: &str) -> Result<Self> {
        let (left, right) = input.lines().map(parse_line).unzip();

        Ok(Self { left, right })
    }

    fn part1(&self) -> Result<u64> {
        let mut list1 = self.left.clone();
        let mut list2 = self.right.clone();

        list1.sort();
        list2.sort();

        Ok(list1
            .iter()
            .zip(list2.iter())
            .map(|(&l1, &l2)| l1.abs_diff(l2))
            .sum())
    }

    fn part2(&self) -> Result<u64> {
        Ok(self
            .left
            .iter()
            .map(|&l1| self.right.iter().filter(|&&l2| l1 == l2).count() as u64 * l1)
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
        let input = r#"3   4
4   3
2   5
1   3
3   9
3   3"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 11);
        assert_eq!(problem.part2()?, 31);

        Ok(())
    }
}
