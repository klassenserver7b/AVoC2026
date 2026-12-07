use std::{
    collections::{HashSet, VecDeque},
    num::ParseIntError,
    str::FromStr,
};

use itertools::{Itertools, repeat_n};

advent_of_code::solution!(5);

#[derive(Debug)]
enum ParseOpError {
    #[allow(dead_code)]
    InvalidInt(ParseIntError),
    UnknownOp,
}

impl From<ParseIntError> for ParseOpError {
    fn from(value: ParseIntError) -> Self {
        Self::InvalidInt(value)
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Append(u64),
    Mul(u64),
    Div(u64),
    Repl(u64, u64),
    Oct,
    Bksp,
}

impl Op {
    pub fn apply(&self, s: String) -> Result<String, ParseOpError> {
        let mut s = s.trim().to_string();

        Ok(match self {
            Self::Append(i) => {
                if s == "0" {
                    s = s.replace('0', "");
                }
                s.push_str(&i.to_string());
                s
            }
            Self::Mul(i) => (s.parse::<u64>().map_err(ParseOpError::from)? * i).to_string(),
            Self::Div(i) => (s.parse::<u64>().map_err(ParseOpError::from)? / i).to_string(),
            Self::Repl(i, j) => s.replace(&i.to_string(), &j.to_string()),
            Self::Oct => {
                format!("{:o}", s.parse::<u64>().map_err(ParseOpError::from)?)
            }
            Self::Bksp => {
                s.pop();
                if s.is_empty() {
                    s = "0".to_string();
                }
                s
            }
        })
    }
}

impl FromStr for Op {
    type Err = ParseOpError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let op = if s.contains('*') {
            Self::Mul(
                s.replace('*', "")
                    .trim()
                    .parse::<u64>()
                    .map_err(ParseOpError::from)?,
            )
        } else if s.contains('/') {
            Self::Div(
                s.replace('/', "")
                    .trim()
                    .parse::<u64>()
                    .map_err(ParseOpError::from)?,
            )
        } else if s.contains("->") {
            let (ls, rs) = s.split_once("->").ok_or(ParseOpError::UnknownOp)?;
            let (l, r): (u64, u64) = (
                ls.parse::<u64>().map_err(ParseOpError::from)?,
                rs.parse::<u64>().map_err(ParseOpError::from)?,
            );
            Self::Repl(l, r)
        } else if s == "bksp" {
            Self::Bksp
        } else if s == "oct" {
            Self::Oct
        } else {
            Self::Append(s.trim().parse::<u64>().map_err(ParseOpError::from)?)
        };
        Ok(op)
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let op_list: Vec<Op> = input
        .split_whitespace()
        .map(|s| Op::from_str(s.replace(['[', ']'], "").trim()).unwrap())
        .collect_vec();

    let ops = repeat_n(op_list.iter(), 3)
        .multi_cartesian_product()
        .collect_vec();

    //ops.iter().for_each(|o| println!("{:?}", o));

    let mut possible: HashSet<u64> = HashSet::new();

    for chain in ops {
        possible.insert(
            chain
                .iter()
                .fold("0".to_string(), |acc, x| x.apply(acc).unwrap())
                .parse::<u64>()
                .unwrap(),
        );
    }

    //println!("possible: {:?}", possible);
    Some(possible.iter().sum())
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let ops: Vec<Op> = input
        .split_whitespace()
        .map(|s| Op::from_str(s.replace(['[', ']'], "").trim()).unwrap())
        .collect();

    let start = "0".to_string();
    let mut seen: HashSet<String> = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([start]);

    while let Some(cur) = queue.pop_front() {
        for op in &ops {
            if let Ok(next) = op.apply(cur.clone())
                && next.len() <= 4
                && seen.insert(next.clone())
            {
                queue.push_back(next);
            }
        }
    }

    // different strings (e.g. "05" vs "5") can be the same number
    let values: HashSet<u64> = seen.iter().map(|s| s.parse().unwrap()).collect();
    Some(values.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
