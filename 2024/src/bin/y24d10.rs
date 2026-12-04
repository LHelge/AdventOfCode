use aoc::{problem::*, utils::*, *};
use std::collections::{HashMap, HashSet};

type Trail = Vec<Position>;

fn find_trails(map: &Vec2d<u8>, trail: &mut Trail) -> Vec<Trail> {
    const DIRECTIONS: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];

    let mut trails = vec![];

    #[allow(clippy::collapsible_if)]
    if let Some(&pos) = trail.last() {
        if let Some(&tile) = map.get(pos) {
            for &dir in DIRECTIONS.iter() {
                let next = pos + dir;

                if let Some(&next_tile) = map.get(next) {
                    if next_tile == tile + 1 {
                        let mut trail = trail.clone();
                        trail.push(next);
                        if next_tile == 9 {
                            trails.push(trail);
                        } else {
                            trails.extend(find_trails(map, &mut trail));
                        }
                    }
                }
            }
        }
    }

    trails
}

struct Problem {
    trails: HashMap<Position, Vec<Trail>>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2024;
    const DAY: u8 = 10;

    fn parse(input: &str) -> Result<Self> {
        let map = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| c.to_digit(10).unwrap() as u8)
                    .collect()
            })
            .collect();
        let map = Vec2d::new(map)?;

        let trails = map
            .iter()
            .filter_map(|(pos, &tile)| {
                if tile == 0 {
                    let mut trail = vec![pos];
                    Some((pos, find_trails(&map, &mut trail)))
                } else {
                    None
                }
            })
            .collect();

        Ok(Self { trails })
    }

    fn part1(&self) -> Result<usize> {
        Ok(self
            .trails
            .values()
            .map(|trails| {
                trails
                    .iter()
                    .map(|trail| *trail.last().unwrap())
                    .collect::<HashSet<Position>>()
                    .len()
            })
            .sum())
    }

    fn part2(&self) -> Result<usize> {
        Ok(self.trails.values().map(|trails| trails.len()).sum())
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
        let input = r#"89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 36);
        assert_eq!(problem.part2()?, 81);

        Ok(())
    }
}
