use std::collections::HashMap;

advent_of_code::solution!(1);

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let numbers = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();
    let mut map: HashMap<u64, u64> = HashMap::new();

    for n in numbers {
        map.entry(n).and_modify(|count| *count += 1).or_insert(0);
    }

    let mut entries: Vec<(u64, u64)> = map.into_iter().collect();
    entries.sort_by_key(|(_, b)| *b);
    entries.reverse();
    Some(entries[0..3].iter().copied().map(|(a, _)| a).product())
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let numbers = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();
    let mut map: HashMap<u64, u64> = HashMap::new();

    for n in numbers {
        map.entry(n).and_modify(|count| *count += 1).or_insert(0);
    }

    let mut entries: Vec<(u64, u64)> = map.into_iter().collect();
    entries.sort_by_key(|(_, b)| *b);
    Some(entries[0..3].iter().copied().map(|(a, _)| a).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
