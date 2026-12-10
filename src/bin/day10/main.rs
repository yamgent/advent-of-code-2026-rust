use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
};

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/10/input.txt");

fn calculate_distances_from_sources(cells: &[Vec<char>], sources_char: char) -> Vec<Vec<usize>> {
    let mut distances = cells
        .iter()
        .map(|row| std::iter::repeat_n(usize::MAX, row.len()).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    cells
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(_c, ch)| **ch == sources_char)
                .map(|(c, _ch)| (r, c))
                .collect::<Vec<_>>()
        })
        .for_each(|coord| {
            let mut unvisited = [(Reverse(0), coord)].into_iter().collect::<BinaryHeap<_>>();
            let mut visited = HashSet::new();

            while let Some((next_distance, next_coord)) = unvisited.pop() {
                if visited.contains(&next_coord) {
                    continue;
                }
                visited.insert(next_coord);

                let next_distance = next_distance.0;

                let left = (next_coord.0, next_coord.1 - 1);
                let right = (next_coord.0, next_coord.1 + 1);
                let up = (next_coord.0 - 1, next_coord.1);
                let down = (next_coord.0 + 1, next_coord.1);

                [left, right, up, down].iter().for_each(|neighbour_coord| {
                    if cells[neighbour_coord.0][neighbour_coord.1] == '#' {
                        return;
                    }

                    let recorded_distance = distances[neighbour_coord.0][neighbour_coord.1];
                    let current_distance = 1 + next_distance;
                    if current_distance < recorded_distance {
                        distances[neighbour_coord.0][neighbour_coord.1] = current_distance;
                        unvisited.push((Reverse(current_distance), *neighbour_coord));
                    }
                });
            }
        });

    distances
}

fn solve_region_p1(region: &str) -> usize {
    let cells = region
        .trim()
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let distances = calculate_distances_from_sources(&cells, '@');

    cells
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(_c, ch)| **ch == 'S')
                .map(|(c, _ch)| (r, c))
                .collect::<Vec<_>>()
        })
        .map(|shelter| distances[shelter.0][shelter.1])
        .sum()
}

fn p1(input: &str) -> String {
    input
        .trim()
        .split("\n\n")
        .map(solve_region_p1)
        .product::<usize>()
        .to_string()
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
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn test_p1_sample() {
        let regions = SAMPLE_INPUT.trim().split("\n\n").collect::<Vec<_>>();
        assert_eq!(regions.len(), 3);

        assert_eq!(solve_region_p1(regions[0]), 28);
        assert_eq!(solve_region_p1(regions[1]), 36);
        assert_eq!(solve_region_p1(regions[2]), 48);

        assert_eq!(p1(SAMPLE_INPUT), "48384");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "38536363008");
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
