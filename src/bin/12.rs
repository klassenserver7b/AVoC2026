use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    str::FromStr,
};

use itertools::Itertools;
use regex::regex;

advent_of_code::solution!(12, 1);

const LEFT: usize = 0;
const DOWN: usize = 1;
const TOP: usize = 2;
const RIGHT: usize = 3;
const ENTRY_PAIRS: [(usize, usize); 6] = [
    (LEFT, DOWN),
    (LEFT, TOP),
    (LEFT, RIGHT),
    (DOWN, TOP),
    (DOWN, RIGHT),
    (TOP, RIGHT),
];

/// Row-major representation of [Positions](crate::Pos)
type Map<T> = Vec<T>;

#[derive(Debug, Clone)]
struct Room {
    size: usize,
    recursive: Map<char>,
    mundane: Map<Pos>,
    connections: [Option<usize>; 6],
}

impl FromStr for Room {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (r_rec, r_mun) = s
            .split_once("\n\n")
            .ok_or("String should be 2 representations separated by 2 newlines".to_owned())?;
        let size = r_rec.lines().count();

        //println!("size: {}\nr1:\n{}\nr2:\n{}", size, r_rec, r_mun);

        let m_rec = r_rec.chars().filter(|c| !c.is_whitespace()).collect_vec();
        let m_mun = r_mun
            .chars()
            .filter_map(|c| {
                if c.is_whitespace() {
                    None
                } else {
                    Some(Pos::try_from(c).ok()?)
                }
            })
            .collect_vec();
        Ok(Self {
            size,
            recursive: m_rec,
            mundane: m_mun,
            connections: [None; 6],
        })
    }
}

impl Room {
    const fn entry_cells(&self) -> [usize; 4] {
        let middle = self.size / 2;
        let last = self.size - 1;
        [
            middle * self.size,
            last * self.size + middle,
            middle,
            middle * self.size + last,
        ]
    }

    pub fn calculate_connections(&mut self) {
        let entries = self.entry_cells();
        self.connections =
            ENTRY_PAIRS.map(|(from, to)| self.shortest_path(entries[from], entries[to]));
    }

    fn shortest_path(&self, start: usize, target: usize) -> Option<usize> {
        dijkstra(start, target, |cell| {
            let (row, col) = (cell / self.size, cell % self.size);
            [
                (row > 0).then(|| cell - self.size),
                (row < self.size - 1).then(|| cell + self.size),
                (col > 0).then(|| cell - 1),
                (col < self.size - 1).then(|| cell + 1),
            ]
            .into_iter()
            .flatten()
            .filter(|&neighbor| self.mundane[neighbor] == Pos::Path)
            .map(|neighbor| (neighbor, 1))
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Default)]
enum Pos {
    #[default]
    Blocked,
    Path,
}

impl TryFrom<char> for Pos {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Blocked),
            '.' => Ok(Self::Path),
            _ => Err("Invalid Character".to_owned()),
        }
    }
}

impl From<Pos> for char {
    fn from(value: Pos) -> Self {
        match value {
            Pos::Blocked => '#',
            Pos::Path => '.',
        }
    }
}

const fn side_node(row: usize, col: usize, side: usize, size: usize) -> usize {
    (row * size + col) * 4 + side
}

fn connect(graph: &mut [Vec<(usize, usize)>], a: usize, b: usize, cost: usize) {
    graph[a].push((b, cost));
    graph[b].push((a, cost));
}

fn expanded_connections(room: &Room, rooms: &HashMap<char, Room>) -> [Option<usize>; 6] {
    let size = room.size;
    let mut graph = vec![Vec::new(); size * size * 4];

    for row in 0..size {
        for col in 0..size {
            let sub_room = &rooms[&room.recursive[row * size + col]];

            for (&(from, to), &walk_cost) in ENTRY_PAIRS.iter().zip(&sub_room.connections) {
                if let Some(cost) = walk_cost {
                    let from = side_node(row, col, from, size);
                    let to = side_node(row, col, to, size);
                    connect(&mut graph, from, to, cost);
                }
            }
            if col + 1 < size {
                let this_right = side_node(row, col, RIGHT, size);
                let next_left = side_node(row, col + 1, LEFT, size);
                connect(&mut graph, this_right, next_left, 1);
            }
            if row + 1 < size {
                let this_down = side_node(row, col, DOWN, size);
                let below_top = side_node(row + 1, col, TOP, size);
                connect(&mut graph, this_down, below_top, 1);
            }
        }
    }

    let middle = size / 2;
    let last = size - 1;
    let entries = [
        side_node(middle, 0, LEFT, size),
        side_node(last, middle, DOWN, size),
        side_node(0, middle, TOP, size),
        side_node(middle, last, RIGHT, size),
    ];
    ENTRY_PAIRS.map(|(from, to)| {
        dijkstra(entries[from], entries[to], |node| {
            graph[node].iter().copied()
        })
    })
}

fn expand_all_rooms(rooms: &mut HashMap<char, Room>) {
    let expanded: Vec<_> = rooms
        .iter()
        .map(|(&id, room)| (id, expanded_connections(room, rooms)))
        .collect();
    for (id, connections) in expanded {
        rooms.get_mut(&id).unwrap().connections = connections;
    }
}

fn dijkstra<Neighbors>(
    start: usize,
    target: usize,
    neighbors: impl Fn(usize) -> Neighbors,
) -> Option<usize>
where
    Neighbors: IntoIterator<Item = (usize, usize)>,
{
    let mut cheapest_known = HashMap::from([(start, 0)]);
    let mut queue = BinaryHeap::from([Reverse((0, start))]);

    while let Some(Reverse((cost, node))) = queue.pop() {
        if node == target {
            return Some(cost);
        }
        if cost > cheapest_known[&node] {
            continue;
        }
        for (next, step_cost) in neighbors(node) {
            let next_cost = cost + step_cost;
            if cheapest_known
                .get(&next).is_none_or(|&known| known > next_cost)
            {
                cheapest_known.insert(next, next_cost);
                queue.push(Reverse((next_cost, next)));
            }
        }
    }
    None
}

fn parse_input(input: &str) -> HashMap<char, Room> {
    let re = regex!(r#"Room\s\"(\S)\":"#);
    input
        .split("\n\n\n")
        .map(|r_str| {
            let trimmed = r_str.trim();
            let identifier: char;

            if let Some(c) = re.captures(trimmed) {
                identifier = c[1].chars().next().unwrap();
            } else {
                panic!("Couldnt parse idnetifier")
            }
            let room = Room::from_str(trimmed[9..].trim()).unwrap();
            (identifier, room)
        })
        .collect::<HashMap<char, Room>>()
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let rooms = parse_input(input);
    for mut r in rooms {
        r.1.calculate_connections();
        // println!("{}: {:?}", r.0, r.1)
    }
    let mut rooms = parse_input(input);
    for r in rooms.values_mut() {
        r.calculate_connections();
    }

    for _ in 0..9 {
        expand_all_rooms(&mut rooms);
    }

    Some(
        rooms
            .get(&'T')
            .unwrap()
            .connections
            .into_iter()
            .find(Option::is_some)
            .unwrap()
            .unwrap() as u64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
