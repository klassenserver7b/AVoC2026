use itertools::Itertools;

advent_of_code::solution!(8);

fn parse_input(input: &str) -> (String, usize, usize) {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .unwrap()
        .strip_prefix("Seed: ")
        .unwrap()
        .to_string();
    let start = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let len = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    (seed, start, len)
}

fn char_at(seed: &str, mut p: i64) -> char {
    let l = seed.len() as i64;

    while p >= l {
        let d = p - l;
        let n = (1 + i64::isqrt(8 * d + 1)) / 2;
        let k = d - n * (n - 1) / 2;
        p = 2 * n - 2 - k;
    }
    seed.chars().nth(p as usize).unwrap()
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, len) = parse_input(input);

    let mut collector = seed.bytes().collect_vec();
    let mut i = 1;

    while collector.len() < (start + len) {
        let mut append = collector[(i - 1)..(i + i - 1)].to_vec();
        append.reverse();

        collector.append(&mut append);
        i += 1;
    }
    //println!("{:?}", collector);
    Some(String::from_utf8_lossy(&collector[(start - 1)..(start + len - 1)]).to_string())
}

pub fn part_two(input: &str) -> Option<String> {
    let (seed, start, len) = parse_input(input);
    let start = start + 100000000000000;

    let ret = ((start-1)..(start + len-1)).map(|p| char_at(&seed, p as i64)).collect::<String>();
    Some(ret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
