use std::collections::HashMap;

advent_of_code::solution!(2);

const PATH: &str = "roygbv";

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let mut sum: u64 = 0;
    let mut ways: String = PATH.to_string().split_off(1);

    for c in input.trim().chars() {
        if ways.len() < PATH.len() * 2 {
            ways += PATH;
        }

        //        println!("{ways}, {c}");
        let dist = ways.find(c).unwrap() + 1;
        //        println!("{dist}");
        sum += dist as u64;
        ways = ways.split_off(dist);
    }
    Some(sum)
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let mut map: HashMap<char, i32> = HashMap::new();
    map.insert('r', 0);
    map.insert('v', 1);
    map.insert('b', 2);
    map.insert('g', 3);
    map.insert('y', 4);
    map.insert('o', 5);

    let mut sorted: Vec<char> = input.trim().chars().collect::<Vec<char>>();
    sorted.sort_by_key(|c| map.get(c));
    //    println!("{:?}", sorted);

    part_one(sorted.into_iter().collect::<String>().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(32));
    }
}
