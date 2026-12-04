use aoc::{intcode::CPU, problem::*, *};

fn run_program(mut cpu: CPU, noun: u64, verb: u64) -> Result<u64> {
    cpu.write(1, noun)?;
    cpu.write(2, verb)?;
    cpu.run()?;
    Ok(cpu.pos0()?)
}

struct Problem {
    cpu: CPU,
}

impl AoCProblem for Problem {
    type Solution1 = u64;
    type Solution2 = u64;

    const YEAR: u16 = 2019;
    const DAY: u8 = 2;

    fn parse(input: &str) -> Result<Self> {
        Ok(Self {
            cpu: CPU::new(input.parse()?),
        })
    }

    fn part1(&self) -> Result<u64> {
        run_program(self.cpu.clone(), 12, 2)
    }

    fn part2(&self) -> Result<u64> {
        for noun in 0..=99 {
            for verb in 0..=99 {
                if run_program(self.cpu.clone(), noun, verb)? == 19690720 {
                    return Ok(100 * noun + verb);
                }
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
    fn examples() {
        let mut cpu = CPU::new("1,9,10,3,2,3,11,0,99,30,40,50".parse().unwrap());
        cpu.run().unwrap();
        assert_eq!(cpu.pos0().unwrap(), 3500);
    }
}
