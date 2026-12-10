use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/10/input.txt");

fn find_all_coords_for_char(cells: &[Vec<char>], character: char) -> Vec<(usize, usize)> {
    cells
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(_c, ch)| **ch == character)
                .map(|(c, _ch)| (r, c))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn calculate_distances_from_sources(cells: &[Vec<char>], sources_char: char) -> Vec<Vec<usize>> {
    let mut distances = cells
        .iter()
        .map(|row| std::iter::repeat_n(usize::MAX, row.len()).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    find_all_coords_for_char(cells, sources_char)
        .into_iter()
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

fn parse_region(region: &str) -> Vec<Vec<char>> {
    region
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn solve_region_p1(region: &str) -> usize {
    let cells = parse_region(region);
    let distances = calculate_distances_from_sources(&cells, '@');
    find_all_coords_for_char(&cells, 'S')
        .into_iter()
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

fn solve_region_p2(region: &str) -> usize {
    let cells = parse_region(region);
    let reverse_distances = calculate_distances_from_sources(&cells, 'S');
    let robots = find_all_coords_for_char(&cells, '@');

    let mut distances = HashMap::new();
    let mut unvisited = [(Reverse(0), Reverse(0), robots.clone())]
        .into_iter()
        .collect::<BinaryHeap<_>>();
    let mut visited = HashSet::new();

    while let Some((_cost, next_distance, next_coords)) = unvisited.pop() {
        if visited.contains(&next_coords) {
            continue;
        }
        visited.insert(next_coords.clone());

        let next_distance = next_distance.0;

        if next_coords
            .iter()
            .all(|robot| cells[robot.0][robot.1] == 'S')
        {
            return next_distance;
        }

        [(0_i32, -1_i32), (0, 1), (-1, 0), (1, 0)]
            .into_iter()
            .for_each(|dir| {
                let neighbour_coords = next_coords
                    .iter()
                    .map(|c| {
                        let candidate_coord =
                            ((c.0 as i32 + dir.0) as usize, (c.1 as i32 + dir.1) as usize);

                        if cells[candidate_coord.0][candidate_coord.1] == '#' {
                            *c
                        } else {
                            candidate_coord
                        }
                    })
                    .collect::<Vec<_>>();

                if visited.contains(&neighbour_coords) {
                    return;
                }

                let recorded_distance = *distances.get(&neighbour_coords).unwrap_or(&usize::MAX);
                let current_distance = 1 + next_distance;
                if current_distance < recorded_distance {
                    *(distances.entry(neighbour_coords.clone()).or_default()) = current_distance;

                    let astar_hueristics = neighbour_coords
                        .iter()
                        .map(|coord| reverse_distances[coord.0][coord.1])
                        .max()
                        .expect("at least one value");

                    unvisited.push((
                        Reverse(current_distance + astar_hueristics),
                        Reverse(current_distance),
                        neighbour_coords,
                    ));
                }
            });
    }

    panic!("found no answer");
}

fn p2(input: &str) -> String {
    input
        .trim()
        .split("\n\n")
        .map(solve_region_p2)
        .product::<usize>()
        .to_string()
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
        let regions = SAMPLE_INPUT.trim().split("\n\n").collect::<Vec<_>>();
        assert_eq!(regions.len(), 3);

        assert_eq!(solve_region_p2(regions[0]), 21);
        assert_eq!(solve_region_p2(regions[1]), 16);
        assert_eq!(solve_region_p2(regions[2]), 34);

        assert_eq!(p2(SAMPLE_INPUT), (21 * 16 * 34).to_string());
    }

    #[test]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "893501280");
    }
}
