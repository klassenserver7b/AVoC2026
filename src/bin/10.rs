use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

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
    pub paths: Option<HashMap<(Point, Point), usize>>,
}

impl Region {
    pub const fn new(
        width: usize,
        height: usize,
        map: Vec<Pos>,
        starts: Vec<Point>,
        targets: Vec<Point>,
        paths: Option<HashMap<(Point, Point), usize>>,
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

    pub fn match_targets(&mut self) {
        let mut paths: HashMap<(Point, Point), usize> = HashMap::new();
        let mut target_set: HashSet<Point> = HashSet::from_iter(self.targets.iter().copied());

        for s in self.starts.clone() {
            'inner: for t in target_set.clone() {
                if let Some(distance) = self.shortest_path(s, t) {
                    paths.insert((s, t), distance);
                    target_set.remove(&t);
                    break 'inner;
                }
            }
        }
        self.paths = Some(paths);
    }
    fn is_blocked(&self, p: Point) -> bool {
        p.1 >= self.width
            || matches!(
                self.map.get(p.0 * self.width + p.1).unwrap_or_default(),
                Pos::Crystal
            )
    }

    fn step(&self, p: Point, (dr, dc): (isize, isize)) -> Point {
        match (p.0.checked_add_signed(dr), p.1.checked_add_signed(dc)) {
            (Some(r), Some(c)) if !self.is_blocked((r, c)) => (r, c),
            _ => p,
        }
    }


   pub fn min_broadcast(&self) -> Option<usize> {
        use std::collections::VecDeque;

        const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
        let n = self.starts.len();
        let cells = self.width * self.height;
        let bits = (cells.max(2) - 1).bit_width() as usize;
        assert!(n * bits <= 128, "too many robots/cells to pack into a u128");
        let mask = (1u128 << bits) - 1;

        // next[cell][dir] = cell after moving (stays if blocked)
        let mut next = vec![[0usize; 4]; cells];
        for r in 0..self.height {
            for c in 0..self.width {
                for (d, &dir) in DIRS.iter().enumerate() {
                    let (nr, nc) = self.step((r, c), dir);
                    next[r * self.width + c][d] = nr * self.width + nc;
                }
            }
        }

        // distance of every cell to its nearest shelter
        let mut dist = vec![u32::MAX; cells];
        let mut q: VecDeque<usize> = VecDeque::new();
        for t in &self.targets {
            let i = t.0 * self.width + t.1;
            dist[i] = 0;
            q.push_back(i);
        }
        while let Some(i) = q.pop_front() {
                        #[allow(clippy::needless_range_loop)]

            for d in 0..4 {
                let j = next[i][d];
                if dist[j] == u32::MAX {
                    dist[j] = dist[i] + 1;
                    q.push_back(j);
                }
            }
        }

        let pack = |s: &[usize]| s.iter().fold(0u128, |acc, &c| (acc << bits) | c as u128);
        let heur = |s: &[usize]| s.iter().map(|&c| dist[c]).max().unwrap_or(0);

        let mut cur: Vec<usize> = self
            .starts
            .iter()
            .map(|p| p.0 * self.width + p.1)
            .collect();
        if cur.iter().any(|&c| dist[c] == u32::MAX) {
            return None;
        }
        cur.sort_unstable();
        let mut nxt = vec![0usize; n];

        let start_key = pack(&cur);
        let mut best: HashMap<u128, u32> = HashMap::new();
        let mut heap: BinaryHeap<Reverse<(u32, u32, u128)>> = BinaryHeap::new();
        best.insert(start_key, 0);
        heap.push(Reverse((heur(&cur), 0, start_key)));

        while let Some(Reverse((_, g, key))) = heap.pop() {
            if best[&key] < g {
                continue;
            }
            let mut k = key;
            for slot in cur.iter_mut().rev() {
                *slot = (k & mask) as usize;
                k >>= bits;
            }
            if heur(&cur) == 0 {
                return Some(g as usize);
            }

            #[allow(clippy::needless_range_loop)]
            for d in 0..4 {
                for i in 0..n {
                    nxt[i] = next[cur[i]][d];
                }
                nxt.sort_unstable();
                if nxt.windows(2).any(|w| w[0] == w[1]) {
                    continue;
                }
                let nk = pack(&nxt);
                let ng = g + 1;
                if best.get(&nk).is_none_or(|&b| ng < b) {
                    best.insert(nk, ng);
                    heap.push(Reverse((ng + heur(&nxt), ng, nk)));
                }
            }
        }
        None
    }

    fn shortest_path(&self, start: Point, target: Point) -> Option<usize> {
        let idx = |p: Point| p.0 * self.width + p.1;
        let blocked = |p: Point| {
            p.1 >= self.width || matches!(self.map.get(idx(p)).unwrap_or_default(), Pos::Crystal)
        };

        if blocked(start) || blocked(target) {
            return None;
        }

        let h = |p: Point| p.0.abs_diff(target.0) + p.1.abs_diff(target.1);

        let mut g = vec![usize::MAX; self.width * self.height];
        let mut open: BinaryHeap<Reverse<(usize, Point)>> = BinaryHeap::new();

        g[idx(start)] = 0;
        open.push(Reverse((h(start), start)));

        while let Some(Reverse((f, cur))) = open.pop() {
            let cur_g = g[idx(cur)];
            if cur == target {
                return Some(cur_g);
            }
            if f > cur_g + h(cur) {
                continue;
            }

            for (dr, dc) in [(-1isize, 0isize), (0, 1), (1, 0), (0, -1)] {
                let (Some(r), Some(c)) =
                    (cur.0.checked_add_signed(dr), cur.1.checked_add_signed(dc))
                else {
                    continue;
                };
                let next = (r, c);
                if blocked(next) {
                    continue;
                }
                let tentative = cur_g + 1;
                if tentative < g[idx(next)] {
                    g[idx(next)] = tentative;
                    open.push(Reverse((tentative + h(next), next)));
                }
            }
        }
        None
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
            if *p == Pos::Robot {
                starts.push((idx / width, idx % width));
                *p = Pos::Path;
            } else if *p == Pos::Shelter {
                targets.push((idx / width, idx % width));
                *p = Pos::Path;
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
            b'.' => Ok(Self::Path),
            b'#' => Ok(Self::Crystal),
            b'@' => Ok(Self::Robot),
            b'S' => Ok(Self::Shelter),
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

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let mut regions = parse_input(input);
    for r in &mut regions {
        r.match_targets();
    }
    Some(
        regions
            .iter()
            .map(|r| r.paths.as_ref().unwrap().values().sum::<usize>())
            .product::<usize>() as u64,
    )
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let regions = parse_input(input);
    regions
        .iter()
        .map(Region::min_broadcast)
        .product::<Option<usize>>()
        .map(|v| v as u64)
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
        assert_eq!(result, Some(11424));
    }
}
