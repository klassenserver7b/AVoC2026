use std::str::FromStr;

use itertools::Itertools;
use regex::regex;

advent_of_code::solution!(11);

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Op {
    AccAdd(i64),
    SubAcc(i64),
    Condition(Box<Op>, Comp),
}

impl Op {
    pub fn apply(&self, acc: i64) -> i64 {
        match self {
            Self::AccAdd(d) => acc + d,
            Self::SubAcc(d) => d - acc,
            Self::Condition(op, comp) => {
                if comp.fulfills(acc) {
                    op.apply(acc)
                } else {
                    acc
                }
            }
        }
    }
}

impl FromStr for Op {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let radd = regex!(r"acc\s\+\s(-?\d+)");
        let rsub = regex!(r"(-?\d+)\s-\sacc");

        let op = if let Some(c) = radd.captures(s) {
            Op::AccAdd(c[1].parse::<i64>().map_err(|e| e.to_string())?)
        } else if let Some(c) = rsub.captures(s) {
            Op::SubAcc(c[1].parse::<i64>().map_err(|e| e.to_string())?)
        } else {
            println!("{s}");
            panic!("Invalid Operation");
        };
        if let Ok(comp) = Comp::from_str(s) {
            Ok(Op::Condition(Box::new(op), comp))
        } else {
            Ok(op)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Comp {
    Greater(i64),
    Lesser(i64),
}

impl Comp {
    pub fn fulfills(&self, test: i64) -> bool {
        match self {
            Self::Greater(d) => test > *d,
            Self::Lesser(d) => test < *d,
        }
    }
}

impl FromStr for Comp {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rif = regex!(r"if\sacc\s([<>])\s(-?\d+)");
        if let Some(c) = rif.captures(s) {
            let num = c[2].parse::<i64>().map_err(|e| e.to_string())?;
            if c[1].trim() == "<" {
                Ok(Comp::Lesser(num))
            } else {
                Ok(Comp::Greater(num))
            }
        } else {
            Err("No Condition found".to_owned())
        }
    }
}

fn parse_input(s: &str) -> Vec<Op> {
    s.lines().map(|l| Op::from_str(l.strip_prefix("acc = ").unwrap()).unwrap()).collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    let ops = parse_input(input);
    let mut acc = 2026;
    for op in ops {
        acc = op.apply(acc);
    }
    Some(acc as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
