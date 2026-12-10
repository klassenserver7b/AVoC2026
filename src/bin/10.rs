use std::{collections::HashSet, str::FromStr};

use itertools::Itertools;

advent_of_code::solution!(10);

type Point = (usize, usize);

#[derive(Debug, Clone)]
#[allow(unused)]
struct Region {
    pub width: usize,
    pub height: usize,
    pub map: Vec<Pos>,
    pub starts: Vec<Point>,
    pub targets: Vec<Point>,
    pub paths: Option<Vec<(Point, Point)>>,
}

impl Region {
    pub fn new(
        width: usize,
        height: usize,
        map: Vec<Pos>,
        starts: Vec<Point>,
        targets: Vec<Point>,
        paths: Option<Vec<(Point, Point)>>,
    ) -> Self {
        Self {
            width,
            height,
            map,
            starts,
            targets,
            paths,
        }
    }

    //FIXME INFINITE LOOP
    fn path_exists(&self, start: Point, target: Point) -> bool {
        if start == target {
            true
        } else if matches!(
            self.map
                .get(start.0 * self.width + start.1)
                .unwrap_or_default(),
            Pos::Crystal
        ) {
            false
        } else {
            let uldr = [
                ((start.0 - 1), start.1),
                (start.0, start.1 + 1),
                ((start.0 + 1), start.1),
                (start.0, start.1 - 1),
            ];
            uldr.iter()
                .map(|d| self.path_exists(*d, target))
                .reduce(|acc, x| acc | x)
                .unwrap()
        }
    }

    pub fn match_targets(&mut self) {
        let mut paths: Vec<(Point, Point)> = Vec::new();
        let mut target_set: HashSet<Point> = HashSet::from_iter(self.targets.iter().cloned());

        for s in self.starts.clone() {
            'inner: for t in target_set.clone() {
                if self.path_exists(s, t) {
                    paths.push((s, t));
                    target_set.remove(&t);
                    break 'inner;
                }
            }
        }
        self.paths = Some(paths);
    }
}

impl FromStr for Region {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.lines().next().ok_or(())?.len();
        let height = s.lines().count();

        let mut map: Vec<Pos> = s
            .lines()
            .map(|l| {
                l.bytes()
                    .map(Pos::try_from)
                    .collect::<Result<Vec<Pos>, ()>>()
            })
            .collect::<Result<Vec<Vec<Pos>>, ()>>()?
            .into_iter()
            .flatten()
            .collect_vec();
        let mut starts: Vec<Point> = Vec::new();
        let mut targets: Vec<Point> = Vec::new();

        for (idx, p) in map
            .iter_mut()
            .enumerate()
            .filter(|(_, p)| **p == Pos::Robot || **p == Pos::Shelter)
        {
            *p = Pos::Path;
            if *p == Pos::Robot {
                starts.push((idx / height, idx % height));
            } else if *p == Pos::Shelter {
                targets.push((idx / height, idx % height));
            }
        }
        Ok(Self::new(width, height, map, starts, targets, None))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
enum Pos {
    Path,
    #[default]
    Crystal,
    Robot,
    Shelter,
}

impl Default for &Pos {
    fn default() -> Self {
        &Pos::Crystal
    }
}

impl TryFrom<u8> for Pos {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'.' => Ok(Pos::Path),
            b'#' => Ok(Pos::Crystal),
            b'@' => Ok(Pos::Robot),
            b'S' => Ok(Pos::Shelter),
            _ => Err(()),
        }
    }
}

fn parse_input(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|s| Region::from_str(s).unwrap())
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut regions = parse_input(input);
    for r in regions.iter_mut() {
        r.match_targets();
    }
    println!("{:?}\n\n paths {:?}", regions, regions[0].paths);
    None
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
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
