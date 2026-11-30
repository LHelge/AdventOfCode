use aoc::{problem::*, *};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, line_ending, multispace1, u8, u16, u64},
    combinator::value,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use std::{
    collections::{BTreeSet, HashMap},
    fmt::Display,
    ops::Sub,
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct TimeStamp {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
}

impl Sub<TimeStamp> for TimeStamp {
    type Output = u8;
    fn sub(self, rhs: TimeStamp) -> Self::Output {
        self.minute.abs_diff(rhs.minute)
    }
}

impl Display for TimeStamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}-{}-{} {}:{}",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum EventType {
    Wake,
    Sleep,
    Begin(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Event {
    time: TimeStamp,
    _type: EventType,
}

fn date(input: &str) -> IResult<&str, (u16, u8, u8)> {
    (u16, preceded(char('-'), u8), preceded(char('-'), u8)).parse(input)
}

fn time(input: &str) -> IResult<&str, (u8, u8)> {
    separated_pair(u8, tag(":"), u8).parse(input)
}

fn time_stamp(input: &str) -> IResult<&str, TimeStamp> {
    let (input, ((year, month, day), (hour, minute))) =
        separated_pair(date, char(' '), time).parse(input)?;

    Ok((
        input,
        TimeStamp {
            year,
            month,
            day,
            hour,
            minute,
        },
    ))
}

fn event_type(input: &str) -> IResult<&str, EventType> {
    alt((
        value(EventType::Wake, tag("wakes up")),
        value(EventType::Sleep, tag("falls asleep")),
        delimited(tag("Guard #"), u64, tag(" begins shift")).map(EventType::Begin),
    ))
    .parse(input)
}

fn event(input: &str) -> IResult<&str, Event> {
    let (input, time) = delimited(tag("["), time_stamp, tag("]")).parse(input)?;
    let (input, _) = multispace1(input)?;
    let (input, _type) = event_type(input)?;

    Ok((input, Event { time, _type }))
}

struct SleepHistogram([u64; 60]);

impl SleepHistogram {
    fn new() -> Self {
        Self([0; 60])
    }

    fn add_period(&mut self, start: TimeStamp, end: TimeStamp) {
        for m in start.minute..end.minute {
            self.0[m as usize] += 1;
        }
    }

    fn total(&self) -> u64 {
        self.0.iter().sum()
    }

    fn sleepiest_minute(&self) -> (u64, u64) {
        let (minute, &times) = self.0.iter().enumerate().max_by_key(|&(_, t)| t).unwrap();
        (minute as u64, times)
    }
}

struct Problem {
    histogram: HashMap<u64, SleepHistogram>,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2018;
    const DAY: u8 = 4;

    fn parse(input: &str) -> Result<Self> {
        let (_, events) = separated_list1(line_ending, event).parse(input).unwrap();

        let events: BTreeSet<Event> = events.into_iter().collect();

        let mut histogram = HashMap::new();

        let mut guard: Option<u64> = None;
        let mut start: Option<TimeStamp> = None;
        for event in events.iter() {
            match event._type {
                EventType::Begin(id) => guard = Some(id),
                EventType::Sleep => start = Some(event.time),
                EventType::Wake => {
                    let guard = guard.ok_or(AoCError::BadInput)?;
                    let start = start.ok_or(AoCError::BadInput)?;
                    let end = event.time;
                    histogram
                        .entry(guard)
                        .or_insert_with(SleepHistogram::new)
                        .add_period(start, end);
                }
            }
        }

        Ok(Self { histogram })
    }

    fn part1(&self) -> Result<u64> {
        let (guard, histogram) = self
            .histogram
            .iter()
            .max_by_key(|(_, h)| h.total())
            .unwrap();
        let (minute, _) = histogram.sleepiest_minute();

        Ok(*guard * minute)
    }

    fn part2(&self) -> Result<Self::Solution2> {
        let (guard, (minute, _)) = self
            .histogram
            .iter()
            .map(|(g, h)| (g, h.sleepiest_minute()))
            .max_by_key(|(_, (_, times))| *times)
            .unwrap();

        Ok(guard * minute)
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
        let input = r#"[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up"#;

        let problem = Problem::parse(input)?;
        assert_eq!(problem.part1()?, 240);
        assert_eq!(problem.part2()?, 4455);

        Ok(())
    }
}
