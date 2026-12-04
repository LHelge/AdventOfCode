use aoc::{problem::*, utils::*, *};
use std::collections::HashSet;

const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

struct Region {
    id: char,
    positions: HashSet<Position>,
}

impl Region {
    fn new(id: char) -> Self {
        Self {
            id,
            positions: HashSet::new(),
        }
    }

    fn add(&mut self, position: Position) {
        self.positions.insert(position);
    }

    fn contains(&self, position: &Position) -> bool {
        self.positions.contains(position)
    }

    fn size(&self) -> usize {
        self.positions.len()
    }

    fn perimeter(&self) -> usize {
        let mut perimeter = 0;
        for &position in self.positions.iter() {
            for direction in DIRECTIONS {
                let neighbour = position + direction;
                if !self.contains(&neighbour) {
                    perimeter += 1;
                }
            }
        }
        perimeter
    }

    fn sides(&self) -> usize {
        // Count the number of corners instead of sides, much easier
        let mut corners = 0;

        for &position in self.positions.iter() {
            let north = position + Direction::North;
            let east = position + Direction::East;
            let south = position + Direction::South;
            let west = position + Direction::West;

            // Outer corners
            if !self.contains(&north) && !self.contains(&west) {
                corners += 1;
            }
            if !self.contains(&north) && !self.contains(&east) {
                corners += 1;
            }
            if !self.contains(&south) && !self.contains(&east) {
                corners += 1;
            }
            if !self.contains(&south) && !self.contains(&west) {
                corners += 1;
            }

            let north_east = position + Direction::NorthEast;
            let north_west = position + Direction::NorthWest;
            let south_east = position + Direction::SouthEast;
            let south_west = position + Direction::SouthWest;

            // Inner corners
            if self.contains(&north) && self.contains(&east) && !self.contains(&north_east) {
                corners += 1;
            }
            if self.contains(&north) && self.contains(&west) && !self.contains(&north_west) {
                corners += 1;
            }
            if self.contains(&south) && self.contains(&east) && !self.contains(&south_east) {
                corners += 1;
            }
            if self.contains(&south) && self.contains(&west) && !self.contains(&south_west) {
                corners += 1;
            }
        }

        corners
    }
}

fn find_region(map: &Vec2d<char>, position: Position, region: &mut Region) {
    const DIRECTIONS: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];

    for direction in DIRECTIONS {
        let neighbour = position + direction;
        if let Some(&id) = map.get(neighbour)
            && id == region.id
            && !region.contains(&neighbour)
        {
            region.add(neighbour);
            find_region(map, neighbour, region);
        }
    }
}

struct Problem {
    regions: Vec<Region>,
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = usize;

    const YEAR: u16 = 2024;
    const DAY: u8 = 12;

    fn parse(input: &str) -> Result<Self> {
        let data = input
            .lines()
            .map(|line| line.chars().collect())
            .collect::<Vec<_>>();
        let data = Vec2d::new(data)?;

        let mut regions: Vec<Region> = vec![];

        for (position, &id) in data.iter() {
            if regions.iter().any(|region| region.contains(&position)) {
                // Already in a region
                continue;
            }

            let mut region = Region::new(id);
            region.add(position);
            find_region(&data, position, &mut region);
            regions.push(region);
        }

        Ok(Self { regions })
    }

    fn part1(&self) -> Result<usize> {
        Ok(self
            .regions
            .iter()
            .map(|region| region.size() * region.perimeter())
            .sum())
    }

    fn part2(&self) -> Result<usize> {
        Ok(self
            .regions
            .iter()
            .map(|region| region.size() * region.sides())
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
    fn example1() -> Result<()> {
        let input = r#"AAAA
BBCD
BBCC
EEEC"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 140);
        assert_eq!(problem.part2()?, 80);

        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let input = r#"OOOOO
OXOXO
OOOOO
OXOXO
OOOOO"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 772);
        assert_eq!(problem.part2()?, 436);

        Ok(())
    }

    #[test]
    fn example3() -> Result<()> {
        let input = r#"RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1930);
        assert_eq!(problem.part2()?, 1206);

        Ok(())
    }

    #[test]
    fn example4() -> Result<()> {
        let input = r#"EEEEE
EXXXX
EEEEE
EXXXX
EEEEE"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 692);
        assert_eq!(problem.part2()?, 236);

        Ok(())
    }

    #[test]
    fn example5() -> Result<()> {
        let input = r#"AAAAAA
AAABBA
AAABBA
ABBAAA
ABBAAA
AAAAAA"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 1184);
        assert_eq!(problem.part2()?, 368);

        Ok(())
    }
}
