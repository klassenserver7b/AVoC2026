use std::str::FromStr;

use itertools::Itertools;
use regex::regex;

advent_of_code::solution!(11);

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Op {
    AccAdd(i64),
    SubAcc(i64),
    Condition(Box<Self>, Comp),
}

impl Op {
    #[must_use]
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

    #[must_use]
    pub fn apply_reversed(&self, accs: &[(i64, i64)]) -> Vec<(i64, i64)> {
        match self {
            Self::AccAdd(d) => accs
                .iter()
                .copied()
                .map(|acc| (acc.0 - d, acc.1 - d))
                .collect_vec(),
            Self::SubAcc(d) => accs
                .iter()
                .copied()
                .map(|acc| (d - acc.1, d - acc.0))
                .collect_vec(),
            Self::Condition(op, comp) => {
                let mut out = Vec::new();
                for &(lo, hi) in accs {
                    let skipped = match comp {
                        Comp::Lesser(d) => (lo.max(*d), hi),
                        Comp::Greater(d) => (lo, hi.min(*d)),
                    };
                    if skipped.0 <= skipped.1 {
                        out.push(skipped);
                    }

                    let mut tmp = vec![(lo, hi)];
                    tmp = op.apply_reversed(&tmp);
                    let (plo, phi) = tmp[0];
                    let applied = match comp {
                        Comp::Lesser(d) => (plo, phi.min(d - 1)),
                        Comp::Greater(d) => (plo.max(d + 1), phi),
                    };
                    if applied.0 <= applied.1 {
                        out.push(applied);
                    }
                }
                out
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
            Self::AccAdd(c[1].parse::<i64>().map_err(|e| e.to_string())?)
        } else if let Some(c) = rsub.captures(s) {
            Self::SubAcc(c[1].parse::<i64>().map_err(|e| e.to_string())?)
        } else {
            println!("{s}");
            panic!("Invalid Operation");
        };
        if let Ok(comp) = Comp::from_str(s) {
            Ok(Self::Condition(Box::new(op), comp))
        } else {
            Ok(op)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum Comp {
    Greater(i64),
    Lesser(i64),
}

impl Comp {
    #[must_use]
    pub const fn fulfills(&self, test: i64) -> bool {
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
                Ok(Self::Lesser(num))
            } else {
                Ok(Self::Greater(num))
            }
        } else {
            Err("No Condition found".to_owned())
        }
    }
}

fn merge(accs: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(accs.len());
    for &(lo, hi) in accs {
        match merged.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

fn parse_input(s: &str) -> Vec<Op> {
    s.lines()
        .map(|l| Op::from_str(l.strip_prefix("acc = ").unwrap()).unwrap())
        .collect_vec()
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let ops = parse_input(input);
    let mut acc = 2026;
    for op in ops {
        acc = op.apply(acc);
    }
    Some(acc as u64)
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let mut ops = parse_input(input);
    ops.reverse();
    let mut accs = vec![(2026, 2026)];

    for op in ops {
        accs = op.apply_reversed(&accs);
        accs.sort_unstable_by_key(|(l, _)| *l);
        accs = merge(&accs);
    }
    Some(accs.iter().map(|(l, h)| h - l + 1).sum::<i64>() as u64)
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
        assert_eq!(result, Some(40));
    }
}
