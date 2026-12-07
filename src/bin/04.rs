advent_of_code::solution!(4);

fn shortest_period(line: &[u8]) -> Option<usize> {
    let len = line.len();
    if len == 0 {
        return None;
    }
    for l in 1..=len {
        let mut pat = vec![0u8; l]; // 0 = column not fixed yet
        let ok = line.iter().enumerate().all(|(i, &c)| {
            if c == b'?' {
                return true;
            }
            let slot = &mut pat[i % l];
            if *slot == 0 {
                *slot = c;
                true
            } else {
                *slot == c
            }
        });
        if ok {
            return Some(l);
        }
    }
    None
}

pub fn part_one(input: &str) -> Option<u64> {
    let lines: Vec<&str> = input.trim().lines().map(str::trim).collect();

    let sum: usize = lines
        .iter()
        .filter_map(|line| shortest_period(line.as_bytes()))
        .sum();

    Some(sum as u64)
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let line = input.replace('\n', "");
    //    println!("{}",line);
    part_one(&line)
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
        assert_eq!(result, Some(16));
    }
}
