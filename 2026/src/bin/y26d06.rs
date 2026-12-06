use std::collections::{HashMap, HashSet, VecDeque};

use aoc::{problem::*, utils::*, *};
use itertools::Itertools;

struct ConnGrid {
    connections: HashMap<u64, HashSet<u64>>,
    p1: Position,
}

impl ConnGrid {
    fn new(p1: Position) -> Self {
        ConnGrid {
            connections: HashMap::new(),
            p1,
        }
    }

    fn add(&mut self, id1: u64, id2: u64) {
        let entry = self.connections.entry(id1).or_default();
        entry.insert(id2);

        let entry = self.connections.entry(id2).or_default();
        entry.insert(id1);
    }

    fn corners(&self) -> Vec<u64> {
        self.connections
            .iter()
            .filter(|(_, c)| c.len() == 2)
            .map(|(k, _)| *k)
            .collect()
    }

    fn sides(&self) -> Result<(Vec<u64>, Vec<u64>)> {
        let corners = self.corners();

        if corners.len() != 4 {
            return Err(AoCError::BadInput);
        }

        let mut sides: Vec<Vec<u64>> = corners
            .pairs()
            .map(|(c1, c2)| self.shortest_path(*c1, *c2).unwrap())
            .sorted_by_key(Vec::len)
            .take(4)
            .collect();

        let top = sides.pop().unwrap();

        let mut bottom = sides
            .iter()
            .find(|s| !top.contains(s.first().unwrap()) && !top.contains(s.last().unwrap()))
            .unwrap()
            .clone();

        // Make sure the vecs have the same orientation
        if !sides.iter().any(|s| {
            (s.first() == top.first() || s.last() == top.first())
                && (s.first() == bottom.first() || s.last() == bottom.first())
        }) {
            bottom.reverse();
        }

        Ok((top, bottom))
    }

    fn shortest_path(&self, start: u64, goal: u64) -> Option<Vec<u64>> {
        // BFS

        let mut parent: HashMap<u64, u64> = HashMap::new();
        let mut visited = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);

        while let Some(node) = queue.pop_front() {
            if node == goal {
                // Walk back from goal to start via parents
                let mut path = vec![goal];
                let mut cur = goal;
                while let Some(&p) = parent.get(&cur) {
                    path.push(p);
                    cur = p;
                }
                path.reverse();
                return Some(path);
            }

            for &next in self.connections.get(&node).into_iter().flatten() {
                if visited.insert(next) {
                    parent.insert(next, node);
                    queue.push_back(next);
                }
            }
        }

        None // goal not reachable
    }

    fn to_grid(&self, tl: u64, tr: u64, bl: u64, br: u64) -> Option<Vec2d<u64>> {
        let left = self.shortest_path(tl, bl)?;
        let right = self.shortest_path(tr, br)?;

        let data = left
            .iter()
            .zip(right)
            .map(|(start, goal)| self.shortest_path(*start, goal).unwrap())
            .collect();

        Some(Vec2d::new(data).unwrap())
    }

    fn check_grid(&self, tl: u64, tr: u64, bl: u64, br: u64, target: u64) -> Option<Position> {
        let grid = self.to_grid(tl, tr, bl, br).unwrap();

        if is_correct(&grid).unwrap() {
            let p1 = grid.find(&1).unwrap().0;

            let offset = self.p1 - p1;

            let p_target = grid.find(&target).unwrap().0 + offset;

            Some(p_target)
        } else {
            None
        }
    }
}

fn is_correct(grid: &Vec2d<u64>) -> Option<bool> {
    let (p1, _) = grid.find(&1)?;
    let (p2, _) = grid.find(&2)?;
    let (p3, _) = grid.find(&3)?;

    Some(p3.x >= p1.x && p1.x >= p2.x && p2.y >= p3.y && p3.y >= p1.y)
}

struct Problem {
    grid: ConnGrid,
    target: u64,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = Position;

    const YEAR: u16 = 2026;
    const DAY: u8 = 6;

    fn parse(input: &str) -> Result<Self> {
        let mut grid = ConnGrid::new(Position::new(47, 30));

        for line in input.lines() {
            let (id, list) = line.split_once('-').ok_or(AoCError::BadInput)?;
            let id1: u64 = id.parse()?;

            for id2 in list.parse_delimited(',')? {
                grid.add(id1, id2);
            }
        }

        Ok(Self { grid, target: 2026 })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        let (top, bottom) = self.grid.sides()?;

        let top_center = top[top.len() / 2];
        let bottom_center = bottom[bottom.len() / 2];

        let center = self
            .grid
            .shortest_path(top_center, bottom_center)
            .ok_or(AoCError::BadInput)?;

        Ok(center[center.len() / 2])
    }

    fn part2(&self) -> Result<Self::Solution2> {
        let (top, bottom) = self.grid.sides()?;

        // Opposing corners
        let o1 = (*top.first().unwrap(), *bottom.last().unwrap());
        let o2 = (*top.last().unwrap(), *bottom.first().unwrap());

        let permutations = [
            (o1.0, o2.0, o2.1, o1.1),
            (o1.1, o2.0, o2.1, o1.0),
            (o1.0, o2.1, o2.0, o1.1),
            (o1.1, o2.1, o2.0, o1.0),
            (o2.0, o1.0, o1.1, o2.1),
            (o2.1, o1.0, o1.1, o2.0),
            (o2.0, o1.1, o1.0, o2.1),
            (o2.1, o1.1, o1.0, o2.0),
        ];

        for (tl, tr, bl, br) in permutations {
            if let Some(p) = self.grid.check_grid(tl, tr, bl, br, self.target) {
                return Ok(p);
            }
        }

        Err(AoCError::BadInput)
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
        let input = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 6);

        Ok(())
    }

    #[test]
    fn examples2() -> Result<()> {
        let input = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

        let mut problem = Problem::parse(input)?;
        problem.target = 7;
        problem.grid.p1 = Position::new(11, 20);

        assert_eq!(problem.part2()?, Position::new(12, 22));

        Ok(())
    }
}
