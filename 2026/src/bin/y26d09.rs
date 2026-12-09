use aoc::{
    problem::*,
    utils::{Position, SimpleDirection as Dir, Vec2d},
    *,
};
use std::{collections::HashSet, fmt::Display};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Node {
    Trace(Trace),
    Obstruct,
    Damage,
}

impl TryFrom<char> for Node {
    type Error = AoCError;

    fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            '#' => Ok(Node::Obstruct),
            '.' => Ok(Node::Damage),
            '|' => Ok(Node::Trace(Trace::Vertical)),
            '-' => Ok(Node::Trace(Trace::Horizontal)),
            'F' => Ok(Node::Trace(Trace::CornerSE)),
            '7' => Ok(Node::Trace(Trace::CornerSW)),
            'L' => Ok(Node::Trace(Trace::CornerNE)),
            'J' => Ok(Node::Trace(Trace::CornerNW)),
            c => Err(AoCError::UnexpectedCharacter(c)),
        }
    }
}

impl Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::Obstruct => write!(f, "█"),
            Node::Damage => write!(f, "░"),
            Node::Trace(Trace::Vertical) => write!(f, "│"),
            Node::Trace(Trace::Horizontal) => write!(f, "─"),
            Node::Trace(Trace::CornerSE) => write!(f, "╭"),
            Node::Trace(Trace::CornerSW) => write!(f, "╮"),
            Node::Trace(Trace::CornerNE) => write!(f, "╰"),
            Node::Trace(Trace::CornerNW) => write!(f, "╯"),
        }
    }
}

impl Node {
    fn print_time(&self) -> usize {
        match self {
            Node::Damage => 0,
            Node::Obstruct => 0,
            Node::Trace(t) => t.print_time(),
        }
    }

    /// None => Uncertain
    /// Some(true) => Connection
    /// Some(false) => No connection
    fn connects(&self, dir: Dir) -> Option<bool> {
        match self {
            Node::Damage => None,
            Node::Obstruct => Some(false),
            Node::Trace(t) => Some(t.connections().contains(&dir)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Vertical,
    Horizontal,
    CornerSE,
    CornerSW,
    CornerNE,
    CornerNW,
}

impl Trace {
    fn print_time(&self) -> usize {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::CornerSE => 5,
            Trace::CornerSW => 7,
            Trace::CornerNE => 11,
            Trace::CornerNW => 13,
        }
    }

    fn connections(&self) -> [Dir; 2] {
        match self {
            Trace::Vertical => [Dir::North, Dir::South],
            Trace::Horizontal => [Dir::East, Dir::West],
            Trace::CornerSE => [Dir::South, Dir::East],
            Trace::CornerSW => [Dir::South, Dir::West],
            Trace::CornerNE => [Dir::North, Dir::East],
            Trace::CornerNW => [Dir::North, Dir::West],
        }
    }

    fn allowed(north: Node, south: Node, east: Node, west: Node) -> Vec<Trace> {
        let mut allowed = Vec::with_capacity(6);

        let north = north.connects(Dir::South);
        let south = south.connects(Dir::North);
        let east = east.connects(Dir::West);
        let west = west.connects(Dir::East);

        if north != Some(true) && east != Some(true) && south != Some(false) && west != Some(false)
        {
            allowed.push(Trace::CornerSW);
        }

        if north != Some(false) && east != Some(true) && south != Some(true) && west != Some(false)
        {
            allowed.push(Trace::CornerNW);
        }

        if north != Some(false) && east != Some(false) && south != Some(true) && west != Some(true)
        {
            allowed.push(Trace::CornerNE);
        }

        if north != Some(true) && east != Some(false) && south != Some(false) && west != Some(true)
        {
            allowed.push(Trace::CornerSE);
        }

        if north != Some(true) && east != Some(false) && south != Some(true) && west != Some(false)
        {
            allowed.push(Trace::Horizontal);
        }

        if north != Some(false) && east != Some(true) && south != Some(false) && west != Some(true)
        {
            allowed.push(Trace::Vertical);
        }

        allowed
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
struct Pcb {
    grid: Vec2d<Node>,
    unobstructed: usize,
}

impl Display for Pcb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.grid)
    }
}

enum Walk {
    Open,
    Closed(usize),
    Broken,
}

impl Pcb {
    fn print_time(&self) -> usize {
        self.grid
            .iter()
            .map(|(p, t)| p.position_factor() * t.print_time())
            .sum()
    }

    fn node(&self, pos: Position) -> Node {
        // regard outside as obstructed
        *self.grid.get(pos).unwrap_or(&Node::Obstruct)
    }

    fn allowed(&self, pos: Position) -> Vec<Trace> {
        let north = self.node(pos + Dir::North);
        let south = self.node(pos + Dir::South);
        let east = self.node(pos + Dir::East);
        let west = self.node(pos + Dir::West);
        Trace::allowed(north, south, east, west)
    }

    fn walk(&self, start: Position, mut dir: Dir, visited: &mut HashSet<Position>) -> Walk {
        let mut curr = start;
        let mut cells = 1;

        loop {
            let next = curr + dir;

            if next == start {
                return Walk::Closed(cells);
            }

            let Node::Trace(t) = self.node(next) else {
                return match self.node(next) {
                    Node::Damage => Walk::Open,
                    _ => Walk::Broken,
                };
            };

            let back = dir.oposite();
            let [d1, d2] = t.connections();
            dir = match (d1 == back, d2 == back) {
                (true, _) => d2,
                (_, true) => d1,
                _ => return Walk::Broken,
            };

            visited.insert(next);
            cells += 1;
            curr = next;
        }
    }

    fn loops_ok(&self) -> bool {
        let mut visited = HashSet::new();

        for (pos, node) in self.grid.iter() {
            let Node::Trace(t) = *node else { continue };
            if !visited.insert(pos) {
                continue;
            }

            let [d1, d2] = t.connections();
            match self.walk(pos, d1, &mut visited) {
                Walk::Broken => return false,
                Walk::Closed(cells) if cells != self.unobstructed => return false,
                Walk::Closed(_) => (),
                Walk::Open => {
                    if let Walk::Broken = self.walk(pos, d2, &mut visited) {
                        return false;
                    }
                }
            }
        }

        true
    }

    fn fix(&self) -> Option<Self> {
        let mut pcb = self.clone();

        let damaged: Vec<Position> = pcb
            .grid
            .iter()
            .filter(|(_, n)| **n == Node::Damage)
            .map(|(p, _)| p)
            .collect();

        loop {
            let mut changed = false;

            for pos in damaged.iter() {
                if pcb.node(*pos) != Node::Damage {
                    continue;
                }

                let allowed = pcb.allowed(*pos);

                if allowed.is_empty() {
                    return None;
                } else if allowed.len() == 1 {
                    pcb.grid.set(*pos, Node::Trace(allowed[0])).unwrap();
                    changed = true;
                }
            }

            if !changed {
                break;
            }
        }

        pcb.loops_ok().then_some(pcb)
    }

    fn guess(&self) -> Option<Self> {
        let Some((pos, _)) = self.grid.find(&Node::Damage) else {
            return Some(self.clone());
        };

        for trace in self.allowed(pos) {
            let mut pcb = self.clone();
            pcb.grid.set(pos, Node::Trace(trace)).unwrap();

            let Some(pcb) = pcb.fix() else { continue };

            if let Some(pcb) = pcb.guess() {
                return Some(pcb);
            }
        }

        None
    }

    fn fill(&self) -> Result<Self> {
        let pcb = self.fix().ok_or(AoCError::BadInput)?;

        pcb.guess().ok_or(AoCError::BadInput)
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
        let grid: Vec2d<Node> = input.parse()?;
        let unobstructed = grid.iter().filter(|(_, t)| **t != Node::Obstruct).count();

        Ok(Problem {
            pcb: Pcb { grid, unobstructed },
        })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        let pcb = self.pcb.fix().ok_or(AoCError::BadInput)?;

        Ok(pcb.print_time())
    }

    fn part2(&self) -> Result<Self::Solution2> {
        let pcb = self.pcb.fill()?;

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
