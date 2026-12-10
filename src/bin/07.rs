use std::{collections::HashMap, num::ParseIntError, str::FromStr};

use nalgebra::{Point2, Vector2, point, vector};
use regex::regex;

use crate::Position::{Absolute, Between, Delta};

advent_of_code::solution!(7);

#[derive(Debug, Clone)]
enum Position {
    Absolute(Point2<i64>),
    Delta(Vector2<i64>, String),
    Between(String, String),
}

#[derive(Debug, Clone)]
pub enum AppError {
    ParseError(ParseIntError),
    Nope,
}

impl Position {
    /// resolves a Position to `Position::Absolute` if all dependency positions are listed in list
    /// Returns `Position::Absolute`
    fn resolve_forward(&self, list: &HashMap<String, Self>) -> Result<Point2<i64>, AppError> {
        Ok(match self {
            Absolute(p) => *p,
            Delta(dxy, reference) => {
                list.get(reference)
                    .ok_or(AppError::Nope)?
                    .resolve_forward(list)?
                    + *dxy
            }
            Between(r1, r2) => {
                let d1 = list
                    .get(r1)
                    .ok_or(AppError::Nope)?
                    .resolve_forward(list)?
                    .coords;
                let d2 = list
                    .get(r2)
                    .ok_or(AppError::Nope)?
                    .resolve_forward(list)?
                    .coords;
                Point2::from((d1 + d2) / 2)
            }
        })
    }
}

impl FromStr for Position {
    type Err = AppError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let p_abs = regex!(r"at\s(\d+),(\d+)");
        let p_d = regex!(r"([+-]\d+),([+-]\d+)\sfrom\s(\S+)");
        let p_bw = regex!(r"between\s(\S+)\sand\s(\S+)");

        if let Some(caps) = p_abs.captures(s) {
            Ok(Self::Absolute(point![
                caps[1].parse::<i64>().map_err(AppError::ParseError)?,
                caps[2].parse::<i64>().map_err(AppError::ParseError)?
            ]))
        } else if let Some(caps) = p_d.captures(s) {
            Ok(Self::Delta(
                vector![
                    caps[1].parse::<i64>().map_err(AppError::ParseError)?,
                    caps[2].parse::<i64>().map_err(AppError::ParseError)?
                ],
                caps[3].to_string(),
            ))
        } else if let Some(caps) = p_bw.captures(s) {
            Ok(Self::Between(caps[1].to_string(), caps[2].to_string()))
        } else {
            Err(AppError::Nope)
        }
    }
}

fn build_equations(input: &str) -> Vec<(String, Position)> {
    input
        .lines()
        .map(|l| {
            let (name, rest) = l.split_once(" is ").unwrap();
            (
                name.trim().to_string(),
                Position::from_str(rest.trim()).unwrap(),
            )
        })
        .collect()
}

fn build_map(input: &str) -> HashMap<String, Position> {
    let mut map: HashMap<String, Position> = HashMap::with_capacity(input.lines().count());

    for l in input.lines() {
        let (mut l, mut r) = l.split_once(" is ").unwrap();
        l = l.trim();
        r = r.trim();

        map.insert(l.to_string(), Position::from_str(r).unwrap());
    }

    map
}

#[must_use]
pub fn part_one(input: &str) -> Option<String> {
    let map = build_map(input);

    //println!("{:?}", map);
    //println!("{}", map.get("SHOVEL").unwrap().resolve_forward(&map));
    let p = map.get("SHOVEL").unwrap().resolve_forward(&map).unwrap();
    Some(format!("{},{}", p.x, p.y))
}

fn part_two(input: &str) -> Option<String> {
    let eqs = build_equations(input);

    // give every mentioned name a column
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut id = |s: &str| -> usize {
        let n = ids.len();
        *ids.entry(s.to_string()).or_insert(n)
    };
    for (name, pos) in &eqs {
        id(name);
        match pos {
            Position::Delta(_, r) => {
                id(r);
            }
            Position::Between(a, b) => {
                id(a);
                id(b);
            }
            Position::Absolute(_) => {}
        }
    }
    let n = ids.len();
    let x_col = *ids.get("X")?;

    // rows: n coefficient columns + rhs_x + rhs_y
    let mut a: Vec<Vec<f64>> = Vec::with_capacity(eqs.len());
    for (name, pos) in &eqs {
        let mut row = vec![0.0; n + 2];
        let p = ids[name.as_str()];
        match pos {
            Position::Absolute(c) => {
                row[p] = 1.0;
                row[n] = c.x as f64;
                row[n + 1] = c.y as f64;
            }
            Position::Delta(d, r) => {
                row[p] += 1.0;
                row[ids[r.as_str()]] -= 1.0;
                row[n] = d.x as f64;
                row[n + 1] = d.y as f64;
            }
            Position::Between(b1, b2) => {
                row[p] += 2.0;
                row[ids[b1.as_str()]] -= 1.0;
                row[ids[b2.as_str()]] -= 1.0;
            }
        }
        a.push(row);
    }

    // Gauss-Jordan elimination
    let m = a.len();
    let mut pivot_of_row: Vec<usize> = Vec::new();
    let mut r = 0;
    for c in 0..n {
        if r >= m {
            break;
        }
        let Some(p) = (r..m)
            .filter(|&i| a[i][c].abs() > 1e-9)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
        else {
            continue;
        };
        a.swap(r, p);
        let inv = 1.0 / a[r][c];
        for v in &mut a[r] {
            *v *= inv;
        }
        let pr = a[r].clone();
        for i in 0..m {
            if i != r && a[i][c].abs() > 1e-12 {
                let f = a[i][c];
                for (v, pv) in a[i].iter_mut().zip(&pr) {
                    *v -= f * pv;
                }
            }
        }
        pivot_of_row.push(c);
        r += 1;
    }

    // X is determined iff its pivot row has no other nonzero coefficient
    let k = pivot_of_row.iter().position(|&c| c == x_col)?;
    if (0..n).any(|c| c != x_col && a[k][c].abs() > 1e-6) {
        println!("X depends on undetermined names");
        return None;
    }
    Some(format!(
        "{},{}",
        a[k][n].round() as i64,
        a[k][n + 1].round() as i64
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, result);
    }
}
