use std::collections::{HashMap, HashSet};

use nalgebra::{Matrix2x1, matrix, vector};

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/06/input.txt");

fn get_grid(input: &str) -> Vec<Vec<i32>> {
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

    grid
}

fn p1(input: &str) -> String {
    let grid = get_grid(input);
    grid[grid.len() / 2][grid.len() / 2].to_string()
}

fn solve_p2(input: &str, q1: (i32, i32), q2: (i32, i32), q3: (i32, i32), target_id: i32) -> String {
    // we can solve it using matrix transformation: https://stackoverflow.com/questions/31257325/converting-points-into-another-coordinate-system
    //
    // suppose the four known points are p1, p2, p3, p4
    // and the three points that we know in the other coordinate system are q1, q2, q3
    // essentially we are finding q4 (the last point for the other coordinate system)
    //
    // p2_delta = p2 - p1
    // p3_delta = p3 - p1
    // q2_delta = q2 - q1
    // q3_delta = q3 - q1
    //
    // define two matrices P and Q
    //
    // P = [p2_delta p3_delta]
    // Q = [q2_delta q3_delta]
    //
    // define M such that
    //
    // M = Q * P^-1
    //
    // Then we can find the fourth point using
    //
    // q4 = q1 + M * (p4 - p1)
    //
    let grid = get_grid(input);

    let q1 = vector![q1.0 as f32, q1.1 as f32];
    let q2 = vector![q2.0 as f32, q2.1 as f32];
    let q3 = vector![q3.0 as f32, q3.1 as f32];

    fn find_id(grid: &[Vec<i32>], id: i32) -> Matrix2x1<f32> {
        for r in 0..grid.len() {
            for c in 0..grid.len() {
                if grid[r][c] == id {
                    return vector![r as f32, c as f32];
                }
            }
        }
        panic!("Invalid ID");
    }

    let p1 = find_id(&grid, 1);
    let p2 = find_id(&grid, 2);
    let p3 = find_id(&grid, 3);
    let pt = find_id(&grid, target_id);

    let p2_delta = p2 - p1;
    let p3_delta = p3 - p1;

    let q2_delta = q2 - q1;
    let q3_delta = q3 - q1;

    let mp = matrix![
        p2_delta.x, p3_delta.x;
        p2_delta.y, p3_delta.y;
    ];

    let mq = matrix![
        q2_delta.x, q3_delta.x;
        q2_delta.y, q3_delta.y;
    ];

    let m = mq * mp.try_inverse().expect("input is valid");

    let qt = q1 + m * (pt - p1);

    format!("{},{}", qt.x, qt.y)
}

fn p2(input: &str) -> String {
    solve_p2(input, (47, 30), (29, 59), (56, 35), 2026)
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
        assert_eq!(
            solve_p2(SAMPLE_INPUT, (11, 20), (10, 22), (12, 20), 7),
            "12,22"
        );
    }

    #[test]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "42,57");
    }

    #[test]
    fn test_p2_stable() {
        // same as test_p1_stable, grid orientation might affect answer
        // if the algorithm is not correct. more runs = higher confidence
        // that algorithm is likely correct.
        (0..25).for_each(|_| {
            assert_eq!(
                solve_p2(SAMPLE_INPUT, (11, 20), (10, 22), (12, 20), 7),
                "12,22"
            );
        });

        (0..25).for_each(|_| {
            assert_eq!(p2(ACTUAL_INPUT), "42,57");
        });
    }
}
