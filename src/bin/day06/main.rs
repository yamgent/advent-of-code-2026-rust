use std::collections::{HashMap, HashSet};

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/06/input.txt");

fn p1(input: &str) -> String {
    let adjacency_list =
        input
            .trim()
            .lines()
            .fold(HashMap::<i32, HashSet<i32>>::new(), |mut acc, line| {
                let (a, b) = line.split_once("-").expect("valid input");
                let a = a.parse().expect("a number");
                b.split(",").for_each(|b| {
                    let b = b.parse().expect("a number");
                    acc.entry(a).or_default().insert(b);
                    acc.entry(b).or_default().insert(a);
                });
                acc
            });

    let grid_length_size = adjacency_list.iter().count().isqrt();
    let mut grid = std::iter::repeat(vec![0; grid_length_size])
        .take(grid_length_size)
        .collect::<Vec<_>>();

    let corner_node = *adjacency_list
        .iter()
        .find(|(_node, neighbours)| neighbours.len() == 2)
        .expect("square should be at least 2x2 so there's always an answer")
        .0;

    grid[0][0] = corner_node;

    let mut remaining_nodes = adjacency_list.keys().copied().collect::<HashSet<_>>();
    remaining_nodes.remove(&grid[0][0]);

    fn compute_node_value(
        target_r: usize,
        target_c: usize,
        grid: &mut [Vec<i32>],
        adjacency_list: &HashMap<i32, HashSet<i32>>,
        remaining_nodes: &mut HashSet<i32>,
    ) {
        grid[target_r][target_c] = if target_r == 0 {
            *(adjacency_list
                .get(&grid[target_r][target_c - 1])
                .expect("input has this node")
                .intersection(&remaining_nodes)
                .next()
                .expect("should still have at least one candidate"))
        } else if target_c == 0 {
            *(adjacency_list
                .get(&grid[target_r - 1][target_c])
                .expect("input has this node")
                .intersection(&remaining_nodes)
                .copied()
                .collect::<HashSet<_>>()
                .intersection(
                    adjacency_list
                        .get(&grid[target_r - 1][target_c])
                        .expect("input has this node"),
                )
                .next()
                .expect("should still have at least one candidate"))
        } else {
            *(adjacency_list
                .get(&grid[target_r][target_c - 1])
                .expect("input has this node")
                .intersection(&remaining_nodes)
                .copied()
                .collect::<HashSet<_>>()
                .intersection(
                    adjacency_list
                        .get(&grid[target_r - 1][target_c])
                        .expect("input has this node"),
                )
                .next()
                .expect("should still have at least one candidate"))
        };
        remaining_nodes.remove(&grid[target_r][target_c]);
    }

    (1..grid_length_size).for_each(|i| {
        compute_node_value(0, i, &mut grid, &adjacency_list, &mut remaining_nodes);
        compute_node_value(i, 0, &mut grid, &adjacency_list, &mut remaining_nodes);

        (1..i).for_each(|r| {
            compute_node_value(r, i, &mut grid, &adjacency_list, &mut remaining_nodes);
        });

        (1..i).for_each(|c| {
            compute_node_value(i, c, &mut grid, &adjacency_list, &mut remaining_nodes);
        });

        compute_node_value(i, i, &mut grid, &adjacency_list, &mut remaining_nodes);
    });

    grid[grid_length_size / 2][grid_length_size / 2].to_string()
}

fn p2(input: &str) -> String {
    let _input = input.trim();
    "".to_string()
}

fn main() {
    println!("{}", p1(ACTUAL_INPUT));
    println!("{}", p2(ACTUAL_INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = r"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_p1_sample() {
        assert_eq!(p1(SAMPLE_INPUT), "6");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "1655");
    }

    #[test]
    fn test_p1_stable() {
        // since there can be many different orientations and rotations possible,
        // the grid generated may not always be the same. While the final answer
        // should always be the same, the algorithm might get lucky sometimes
        // and generate the correct solution by chance.
        //
        // hence, the purpose of this test case is to ensure that the answer remains
        // stable throughout multiple runs. If so, we have a higher confidence
        // that it is not due to the algorithm getting lucky.
        (0..10).for_each(|_| {
            assert_eq!(p1(SAMPLE_INPUT), "6");
        });

        (0..10).for_each(|_| {
            assert_eq!(p1(ACTUAL_INPUT), "1655");
        });
    }

    #[test]
    fn test_p2_sample() {
        assert_eq!(p2(SAMPLE_INPUT), "");
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "");
    }
}
