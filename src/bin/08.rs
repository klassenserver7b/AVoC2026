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

fn char_at(seed: &str, mut pos: i64) -> char {
    let len = seed.len() as i64;

    while pos >= len {
        let delta = pos - len;
        let segment = (1 + i64::isqrt(8 * delta + 1)) / 2;
        let offset = delta - segment * (segment - 1) / 2;
        pos = 2 * segment - 2 - offset;
    }
    seed.chars().nth(pos as usize).unwrap()
}

#[must_use]
pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, len) = parse_input(input);

    let ret = ((start-1)..(start + len-1)).map(|p| char_at(&seed, p as i64)).collect::<String>();
    Some(ret)

    /* trivial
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
    */
}

#[must_use]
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
