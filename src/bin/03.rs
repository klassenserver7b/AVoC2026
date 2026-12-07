advent_of_code::solution!(3);

fn parse_input(input: &str) -> (usize, Vec<bool>) {
    let n = input.lines().next().unwrap().trim().len();

    let mut map = vec![false; n * n];

    for (idx, l) in input.lines().enumerate() {
        for (c_idx, c) in l.chars().enumerate() {
            map[idx * n + c_idx] = match c {
                '#' => true,
                '.' => false,
                _ => unimplemented!("PLS SEND HELP!!!"),
            };
        }
    }

    (n, map)
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let (n, map) = parse_input(input);
    let mut sum = 0;

    for s in 1..n {
        // rect size
        for y in 0..(n - s) {
            // row
            for x in 0..(n - s) {
                // col
                if map[y * n + x]
                    && map[y * n + (x + s)]
                    && map[(y + s) * n + x]
                    && map[(y + s) * n + (x + s)]
                {
                    sum += 1;
                }
            }
        }
    }

    Some(sum)
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let (n, map) = parse_input(input);
    let mut sum = 0;

    for s in 1..n {
        // rect size
        for i2 in 0..s {
            // split
            for y in 0..(n - s) {
                // row
                for x in 0..(n - s) {
                    // col
                    if map[y * n + x + i2]
                        && map[(y + i2) * n + (x + s)]
                        && map[(y + s - i2) * n + x]
                        && map[(y + s) * n + (x + s - i2)]
                    {
                        sum += 1;
                    }
                }
            }
        }
    }

    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(5));
    }
}
