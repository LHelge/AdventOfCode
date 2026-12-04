use std::collections::HashMap;

use aoc::{problem::*, *};

fn splitter(row: &str) -> Result<(String, String)> {
    let (object, orbiter) = row.split_once(')').ok_or(AoCError::BadInput)?;

    Ok((orbiter.to_owned(), object.to_owned()))
}

fn count_orbits(orbits: &HashMap<String, String>, object: &str) -> usize {
    match orbits.get(object) {
        Some(object) => count_orbits(orbits, object) + 1,
        None => 0,
    }
}

struct Problem {
    orbits: HashMap<String, String>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2019;
    const DAY: u8 = 6;

    fn parse(input: &str) -> Result<Self> {
        Ok(Self {
            orbits: input.lines().map(splitter).collect::<Result<_>>()?,
        })
    }

    fn part1(&self) -> Result<usize> {
        Ok(self
            .orbits
            .keys()
            .map(|object| count_orbits(&self.orbits, object))
            .sum())
    }

    fn part2(&self) -> Result<usize> {
        let mut current = self.orbits.get("YOU");
        let mut target = self.orbits.get("SAN");

        let mut you_hops: HashMap<String, usize> = HashMap::new();
        let mut santa_hops: HashMap<String, usize> = HashMap::new();

        let mut hops = 0;
        loop {
            if let Some(c) = current {
                you_hops.insert(c.clone(), hops);

                if let Some(san) = santa_hops.get(c) {
                    return Ok(san + hops);
                }

                current = self.orbits.get(c);
            }
            if let Some(t) = target {
                santa_hops.insert(t.clone(), hops);

                if let Some(you) = you_hops.get(t) {
                    return Ok(you + hops);
                }

                target = self.orbits.get(t);
            }

            hops += 1;
        }
    }
}

fn main() -> Result<()> {
    Problem::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example2() -> Result<()> {
        let input = r#"COM)B
B)C
C)D
D)E
E)F
B)G
G)H
D)I
E)J
J)K
K)L
K)YOU
I)SAN"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 54);
        assert_eq!(problem.part2()?, 4);

        Ok(())
    }
}
