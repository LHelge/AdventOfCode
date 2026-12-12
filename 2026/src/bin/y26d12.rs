use aoc::{
    problem::*,
    utils::{Graph, Pairable, Parser, Position, SimpleDirection as Dir, Vec2d},
    *,
};
use std::collections::HashMap;
use strum::IntoEnumIterator;

fn centre_doors<T>(grid: &Vec2d<T>) -> impl Iterator<Item = (Dir, Position)> + use<T> {
    let (width, height) = (grid.width(), grid.height());

    [
        (Dir::North, Position::new(width / 2, 0)),
        (Dir::South, Position::new(width / 2, height - 1)),
        (Dir::West, Position::new(0, height / 2)),
        (Dir::East, Position::new(width - 1, height / 2)),
    ]
    .into_iter()
}

struct RawMundaneRoom(Vec2d<bool>);

impl RawMundaneRoom {
    fn is_open(&self, pos: Position) -> bool {
        self.0.get(pos) == Some(&true)
    }
}

impl Graph for RawMundaneRoom {
    type State = Position;

    fn successors(&self, state: &Self::State) -> impl IntoIterator<Item = Self::State> {
        Dir::iter()
            .map(|dir| *state + dir)
            .filter(|pos| self.is_open(*pos))
    }
}

#[derive(Debug, Clone)]
struct MundaneRoom(HashMap<(Dir, Dir), usize>);

impl MundaneRoom {
    fn opens_to(&self, dir: Dir) -> bool {
        self.0.keys().any(|(d, _)| *d == dir)
    }
}

impl From<RawMundaneRoom> for MundaneRoom {
    fn from(room: RawMundaneRoom) -> Self {
        let doors: Vec<_> = centre_doors(&room.0)
            .filter(|(_, pos)| room.is_open(*pos))
            .collect();

        let mut paths = HashMap::new();

        for (from, to) in doors.pairs() {
            if let Some((_, len)) = room.dijkstra(from.1, to.1) {
                paths.insert((from.0, to.0), len);
                paths.insert((to.0, from.0), len);
            }
        }

        Self(paths)
    }
}

struct ExpandedRoom<'a>(Vec2d<&'a MundaneRoom>);

impl ExpandedRoom<'_> {
    fn opens_to(&self, pos: Position, dir: Dir) -> bool {
        self.0.get(pos).is_some_and(|room| room.opens_to(dir))
    }
}

impl Graph for ExpandedRoom<'_> {
    type State = (Position, Dir);

    fn successors(&self, &(pos, door): &Self::State) -> impl IntoIterator<Item = Self::State> {
        let inside = self.0.get(pos).into_iter().flat_map(move |room| {
            room.0
                .keys()
                .filter(move |(from, _)| *from == door)
                .map(move |(_, to)| (pos, *to))
        });

        let next = (pos + door, door.oposite());
        let outside = self.opens_to(next.0, next.1).then_some(next);

        inside.chain(outside)
    }

    fn step_cost(&self, from: &Self::State, to: &Self::State) -> usize {
        if from.0 == to.0 {
            self.0.get(from.0).unwrap().0[&(from.1, to.1)]
        } else {
            1
        }
    }
}

impl From<ExpandedRoom<'_>> for MundaneRoom {
    fn from(room: ExpandedRoom) -> Self {
        let doors: Vec<_> = centre_doors(&room.0)
            .filter(|(side, pos)| room.opens_to(*pos, *side))
            .collect();

        let mut paths = HashMap::new();

        for (from, to) in doors.pairs() {
            if let Some((_, len)) = room.dijkstra((from.1, from.0), (to.1, to.0)) {
                paths.insert((from.0, to.0), len);
                paths.insert((to.0, from.0), len);
            }
        }

        Self(paths)
    }
}

#[derive(Debug, Clone)]
struct Room {
    mundane: MundaneRoom,
    recursive: Vec2d<char>,
}

impl Room {
    fn parse(input: &str) -> Result<(char, Self)> {
        let (name, rooms) = input.split_once("\n\n").ok_or(AoCError::BadInput)?;
        let (recursive, mundane) = rooms.split_once("\n\n").ok_or(AoCError::BadInput)?;

        let name = name.chars().nth(6).ok_or(AoCError::BadInput)?;

        let recursive = recursive.parse_char_grid()?;
        let mundane = mundane.parse_bool_grid('.', '#')?;

        let mundane = RawMundaneRoom(mundane).into();

        Ok((name, Room { mundane, recursive }))
    }
}

struct Problem {
    rooms: HashMap<char, Room>,
}

type Level = HashMap<char, MundaneRoom>;

impl Problem {
    fn base(&self) -> Level {
        self.rooms
            .iter()
            .map(|(name, room)| (*name, room.mundane.clone()))
            .collect()
    }

    fn expand(&self, previous: &Level) -> Level {
        self.rooms
            .iter()
            .map(|(name, room)| {
                let expanded = ExpandedRoom(room.recursive.map(|r| &previous[r]));
                (*name, expanded.into())
            })
            .collect()
    }

    fn expand_to(&self, depth: usize) -> Level {
        let mut level = self.base();

        for _ in 0..=depth {
            level = self.expand(&level);
        }

        level
    }
}

impl AoCProblem for Problem {
    type Solution1 = usize;
    type Solution2 = u64;

    const YEAR: u16 = 2026;
    const DAY: u8 = 12;

    fn parse(input: &str) -> Result<Self> {
        let rooms = input
            .split("\n\n\n")
            .map(Room::parse)
            .collect::<Result<HashMap<_, _>>>()?;
        Ok(Self { rooms })
    }

    fn part1(&self) -> Result<Self::Solution1> {
        let level = self.expand_to(8);

        level
            .get(&'T')
            .ok_or(AoCError::BadInput)?
            .0
            .get(&(Dir::West, Dir::East))
            .copied()
            .ok_or(AoCError::BadInput)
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
    fn examples() -> Result<()> {
        let input = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 19472200);

        Ok(())
    }
}
