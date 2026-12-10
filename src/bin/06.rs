use itertools::Itertools;
use nalgebra::{Matrix2, Point2, point};
use petgraph::{graph::UnGraph, matrix_graph::NodeIndex};

advent_of_code::solution!(6);

#[must_use]
pub fn parse_to_square_vec(input: &str) -> (UnGraph<u32, ()>, Vec<NodeIndex<u32>>, u32) {
    let edges: Vec<(u32, u32)> = input
        .lines()
        .flat_map(|l| {
            let (sn, dns) = l.split_once('-').unwrap();
            let sn = sn.parse::<u32>().unwrap();
            dns.split(',')
                .map(|s| (sn, s.parse::<u32>().unwrap()))
                .collect_vec()
        })
        .collect_vec();

    let g: UnGraph<u32, ()> = UnGraph::<u32, ()>::from_edges(edges);
    let corner_idx = g
        .node_indices()
        .find(|idx| g.neighbors(*idx).count() == 2)
        .unwrap();

    let mut visited_nodes: Vec<NodeIndex<u32>> = Vec::with_capacity(g.node_count());
    let mut seen = vec![false; g.node_count()];

    seen[corner_idx.index()] = true;
    visited_nodes.push(corner_idx);

    loop {
        let next = g
            .neighbors(*visited_nodes.last().unwrap())
            .find(|n| !visited_nodes.contains(n) && g.neighbors(*n).count() == 3);
        if let Some(idx) = next {
            seen[idx.index()] = true;
            visited_nodes.push(idx);
        } else {
            let end = g
                .neighbors(*visited_nodes.last().unwrap())
                .find(|n| g.neighbors(*n).count() == 2)
                .unwrap();
            seen[end.index()] = true;
            visited_nodes.push(end);
            break;
        }
    }

    let row_size = visited_nodes.len();

    let mut row_idx = 0;
    'line_loop: loop {
        for idx in row_idx * row_size..visited_nodes.len() {
            if let Some(next_idx) = g
                .neighbors(visited_nodes[idx])
                .find(|n_idx| !seen[n_idx.index()])
            {
                seen[next_idx.index()] = true;
                visited_nodes.push(next_idx);
            } else {
                break 'line_loop;
            }
        }
        row_idx += 1;
    }

    (g, visited_nodes, row_size as u32)
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let (_, square, size) = parse_to_square_vec(input);
    Some(
        square
            .get((size / 2 * size + size / 2) as usize)
            .unwrap()
            .index() as u64,
    )
}

#[must_use]
pub fn part_two(input: &str) -> Option<String> {
    let (_, square, size) = parse_to_square_vec(input);
    let mut local: [Point2<f64>; 3] = [Point2::default(); 3];
    let mut local_dest: Point2<f64> = Point2::default();
    let actual: [Point2<f64>; 3] = [point![47.0, 30.0], point![29.0, 59.0], point![56.0, 35.0]];

    for (i, e) in square.iter().enumerate() {
        if e.index() == 1 {
            local[0] = point![(i / size as usize) as f64, (i % size as usize) as f64];
        } else if e.index() == 2 {
            local[1] = point![(i / size as usize) as f64, (i % size as usize) as f64];
        } else if e.index() == 3 {
            local[2] = point![(i / size as usize) as f64, (i % size as usize) as f64];
        } else if e.index() == 2026 {
            local_dest = point![(i / size as usize) as f64, (i % size as usize) as f64];
        }
    }

    let lm = Matrix2::from_columns(&[local[1] - local[0], local[2] - local[0]]);
    let am = Matrix2::from_columns(&[actual[1] - actual[0], actual[2] - actual[0]]);
    let m = am * lm.try_inverse().unwrap();

    let actual_dest = actual[0] + m * (local_dest - local[0]);
    Some(format!("{},{}", actual_dest.x.round() as u64, actual_dest.y.round() as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("29,59".to_string()));
    }
}
