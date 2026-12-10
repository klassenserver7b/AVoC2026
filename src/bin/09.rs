use itertools::Itertools;
use num_enum::TryFromPrimitive;

advent_of_code::solution!(9);

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, TryFromPrimitive)]
enum Direction {
    Top = 0b1000,
    Right = 0b0100,
    Down = 0b0010,
    Left = 0b0001,
}
impl Direction {
    pub const fn top(&self) -> bool {
        *self as u8 >> 3 & 1 != 0
    }
    pub const fn right(&self) -> bool {
        *self as u8 >> 2 & 1 != 0
    }
    pub const fn down(&self) -> bool {
        *self as u8 >> 1 & 1 != 0
    }
    pub const fn left(&self) -> bool {
        *self as u8 & 1 != 0
    }

    pub const fn opposite(&self) -> Self {
        match self {
            Self::Top => Self::Down,
            Self::Down => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default, TryFromPrimitive)]
enum Pos {
    #[default]
    Blocked = 0b0000,
    Damaged = 0b1111,
    Vertical = 0b1010,
    Horizontal = 0b0101,
    DR = 0b0110,
    DL = 0b0011,
    UR = 0b1100,
    UL = 0b1001,
}

impl Pos {
    pub const fn top(&self) -> bool {
        *self as u8 >> 3 & 1 != 0
    }
    pub const fn right(&self) -> bool {
        *self as u8 >> 2 & 1 != 0
    }
    pub const fn down(&self) -> bool {
        *self as u8 >> 1 & 1 != 0
    }
    pub const fn left(&self) -> bool {
        *self as u8 & 1 != 0
    }

    pub const fn to_millis(self) -> u64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::DR => 5,
            Self::DL => 7,
            Self::UR => 11,
            Self::UL => 13,
            Self::Blocked | Self::Damaged => 0,
        }
    }
}

impl From<char> for Pos {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Blocked,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::DR,
            '7' => Self::DL,
            'L' => Self::UR,
            'J' => Self::UL,
            _ => panic!("HELP!"),
        }
    }
}

impl From<Pos> for char {
    fn from(value: Pos) -> Self {
        match value{
            Pos::Blocked => '#',
            Pos::Damaged => '.',
            Pos::Vertical => '|',
            Pos::Horizontal => '-',
            Pos::DR => 'F',
            Pos::DL => '7',
            Pos::UR => 'L',
            Pos::UL => 'J',
        }
    }
}

fn parse_input(input: &str) -> (usize, Vec<Pos>) {
    (
        input.lines().count(),
        input
            .lines()
            .flat_map(|l| l.chars().map(Pos::from).collect_vec())
            .collect_vec(),
    )
}

#[allow(clippy::obfuscated_if_else)]
fn find_viable_connections(i: usize, j: usize, len: usize, states: &[Pos]) -> Vec<Pos> {
    let (u, r, d, l) = (
        (i > 0)
            .then(|| states[(i - 1) * len + j])
            .unwrap_or_default(),
        (j < len - 1)
            .then(|| states[i * len + (j + 1)])
            .unwrap_or_default(),
        (i < len - 1)
            .then(|| states[(i + 1) * len + j])
            .unwrap_or_default(),
        (j > 0)
            .then(|| states[i * len + (j - 1)])
            .unwrap_or_default(),
    );
    [
        Pos::Vertical,
        Pos::Horizontal,
        Pos::DR,
        Pos::DL,
        Pos::UR,
        Pos::UL,
    ]
    .iter()
    .copied()
    .filter(|p| {
        if p.top() != u.down() && u != Pos::Damaged {
            return false;
        }
        if p.right() != r.left() && r != Pos::Damaged {
            return false;
        }
        if p.down() != d.top() && d != Pos::Damaged {
            return false;
        }
        if p.left() != l.right() && l != Pos::Damaged {
            return false;
        }
        true
    })
    .collect_vec()
}

fn complete_pcb(len: usize, states: &mut [Pos]) {
    'knecht: loop {
        for i in 0..len {
            for j in 0..len {
                if states[i * len + j] == Pos::Damaged {
                    let possibilities = find_viable_connections(i, j, len, states);
                    assert_ne!(possibilities, [] as [Pos; 0]);
                    if possibilities.len() == 1 {
                        states[i * len + j] = possibilities[0];
                        continue 'knecht;
                    }
                }
            }
        }
        break;
    }
}

fn contains_loop(
    len: usize,
    states: &[Pos],
    anchor_pos: (usize, usize),
    blocked_count: usize,
) -> bool {
    let anchor = states[anchor_pos.0 * len + anchor_pos.1];

    let start_dir = match anchor {
        Pos::DL | Pos::DR | Pos::Vertical => Direction::Down,
        Pos::UL | Pos::UR => Direction::Top,
        Pos::Horizontal => Direction::Left,
        _ => panic!("Cant start on Blocked / Broken"),
    };

    trace_loop(
        len,
        states,
        anchor_pos,
        (
            anchor_pos.0 - usize::from(start_dir.top()) + usize::from(start_dir.down()),
            anchor_pos.1 - usize::from(start_dir.left()) + usize::from(start_dir.right()),
        ),
        start_dir.opposite(),
        len * len - blocked_count - 1,
    )
}

fn trace_loop(
    len: usize,
    states: &[Pos],
    anchor_pos: (usize, usize),
    current_pos: (usize, usize),
    coming_from: Direction,
    remaining_steps: usize,
) -> bool {
    if remaining_steps == 0 {
        return false;
    }
    if anchor_pos == current_pos {
        return true;
    }
    let current = states[current_pos.0 * len + current_pos.1];
    if current == Pos::Damaged || ((current as u8) & (coming_from as u8)) == 0 {
        return false;
    }

    let next_dir = Direction::try_from_primitive(
        states[current_pos.0 * len + current_pos.1] as u8 ^ coming_from as u8,
    )
    .unwrap();

    trace_loop(
        len,
        states,
        anchor_pos,
        (
            current_pos.0 - usize::from(next_dir.top()) + usize::from(next_dir.down()),
            current_pos.1 - usize::from(next_dir.left()) + usize::from(next_dir.right()),
        ),
        next_dir.opposite(),
        remaining_steps - 1,
    )
}

fn brute_force_pcb(len: usize, mut states: Vec<Pos>, blocked_count: usize) -> Option<Vec<Pos>> {
    let mut open_pos: Option<(usize, usize, Vec<Pos>)>;
    'knecht: loop {
        open_pos = None;
        for i in 0..len {
            for j in 0..len {
                if states[i * len + j] == Pos::Damaged {
                    let possibilities = find_viable_connections(i, j, len, &states);
                    if possibilities.is_empty() {
                        return None;
                    } else if possibilities.len() == 1 {
                        states[i * len + j] = possibilities[0];
                        if contains_loop(len, &states, (i, j), blocked_count) {
                            return None;
                        }
                        continue 'knecht;
                    }
                    open_pos = Some((i, j, possibilities));
                }
            }
        }
        break;
    }

    if let Some((i, j, possibilities)) = open_pos {
        for poss in possibilities {
            let mut state_clone = states.clone();
            state_clone[i * len + j] = poss;
            if contains_loop(len, &state_clone, (i, j), blocked_count) {
                continue;
            }
            if let Some(s) = brute_force_pcb(len, state_clone, blocked_count) {
                return Some(s);
            }
        }
        return None;
    }

    Some(states)
}

fn production_costs(len: usize, states: &[Pos]) -> u64 {
    let mut sum = 0;

    for i in 0..len {
        for j in 0..len {
            sum += (1 + i + j * 1000) as u64 * states[i * len + j].to_millis();
        }
    }
    sum
}

#[allow(unused)]
fn print_state(len: usize, states: &[Pos]) {
    for line in states
        .iter()
        .map(|p| Into::<char>::into(*p))
        .collect_vec()
        .chunks(len)
        .map(|c| c.iter().collect::<String>())
    {
        println!("{line}");
    }
    println!();
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let (len, mut states) = parse_input(input);
    complete_pcb(len, &mut states);
    Some(production_costs(len, &states))
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let (len, mut states) = parse_input(input);

    let blocked_count = states.iter().filter(|s| **s == Pos::Blocked).count();
    states = brute_force_pcb(len, states, blocked_count).unwrap();
    //print_state(len, &states);
    Some(production_costs(len, &states))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2663193));
    }
}
