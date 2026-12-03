use std::collections::HashSet;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/03/input.txt");

struct Map {
    cells: HashSet<(i32, i32)>,
    size: (usize, usize),
}

fn parse_map(input: &str) -> Map {
    let input = input.trim();

    let size = (
        input
            .lines()
            .next()
            .expect("at least one line")
            .chars()
            .count(),
        input.lines().count(),
    );

    let cells = input
        .lines()
        .enumerate()
        // TODO: can it be map_reduce and then collect?
        .fold(HashSet::new(), |mut acc, (y, line)| {
            line.chars().enumerate().for_each(|(x, ch)| {
                if ch == '#' {
                    acc.insert((x as i32, y as i32));
                }
            });
            acc
        });

    Map { cells, size }
}

fn p1(input: &str) -> String {
    let map = parse_map(input);

    map.cells
        .iter()
        .map(|start| {
            let max_inner_size = (map.size.0 as i32 - start.0).min(map.size.1 as i32 - start.1);
            (1..max_inner_size)
                .filter(|inner_size| {
                    let end = (start.0 + inner_size, start.1 + inner_size);

                    map.cells.contains(&end)
                        && map.cells.contains(&(start.0, end.1))
                        && map.cells.contains(&(end.0, start.1))
                })
                .count()
        })
        .sum::<usize>()
        .to_string()
}

fn p2(input: &str) -> String {
    let map = parse_map(input);

    map.cells
        .iter()
        .map(|corner_1| {
            map.cells
                .iter()
                .filter(|corner_2| corner_2.0 > corner_1.0 && corner_2.1 >= corner_1.1)
                .filter(|corner_2| {
                    let dir_12_vec = (corner_2.0 - corner_1.0, corner_2.1 - corner_1.1);
                    // rotate 90 deg using the trick of complex numbers
                    // (a + bi) * i = (-b + ai)
                    let dir_23_vec = (-dir_12_vec.1, dir_12_vec.0);
                    let dir_34_vec = (-dir_23_vec.1, dir_23_vec.0);

                    let corner_3 = (corner_2.0 + dir_23_vec.0, corner_2.1 + dir_23_vec.1);
                    let corner_4 = (corner_3.0 + dir_34_vec.0, corner_3.1 + dir_34_vec.1);

                    map.cells.contains(&corner_3) && map.cells.contains(&corner_4)
                })
                .count()
        })
        .sum::<usize>()
        .to_string()
}

fn main() {
    println!("{}", p1(ACTUAL_INPUT));
    println!("{}", p2(ACTUAL_INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1_sample() {
        assert_eq!(
            p1(r"
#...#
.....
.....
.....
#...#
"),
            "1"
        );

        assert_eq!(
            p1(r"
.#..#
.....
.....
.#..#
.....
"),
            "1"
        );

        assert_eq!(
            p1(r"
.....
.....
.##..
.##..
.....
"),
            "1"
        );

        assert_eq!(
            p1(r"
#.###
.##.#
##.##
.#.#.
.##.#
"),
            "1"
        );

        assert_eq!(
            p1(r"
#..#
.##.
.##.
#..#
"),
            "2"
        );

        assert_eq!(
            p1(r"
#...#
.....
..#.#
.....
#.#.#
"),
            "2"
        );

        assert_eq!(
            p1(r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"),
            "2"
        );

        assert_eq!(
            p1(r"
.##..
.##.#
.....
#.##.
..##.
"),
            "2"
        );

        assert_eq!(
            p1(r"
#.#.#
.....
#.#.#
.....
#.#.#
"),
            "5"
        );

        assert_eq!(
            p1(r"
#####
#####
#####
#####
#####
"),
            "30"
        );
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "290");
    }

    #[test]
    fn test_p2_sample() {
        assert_eq!(
            p2(r"
#...#
.....
.....
.....
#...#
"),
            "1"
        );

        assert_eq!(
            p2(r"
.#...
....#
.....
#....
...#.
"),
            "1"
        );

        assert_eq!(
            p2(r"
..#..
.....
#...#
.....
..#..
"),
            "1"
        );

        assert_eq!(
            p2(r"
....#..
.......
#......
.......
......#
.......
..#....
"),
            "1"
        );

        assert_eq!(
            p2(r"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"),
            "6"
        );

        assert_eq!(
            p2(r"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"),
            "6"
        );

        assert_eq!(
            p2(r"
#.###
.##.#
##.##
.#.#.
.##.#
"),
            "5"
        );

        assert_eq!(
            p2(r"
#######
#######
#######
#######
#######
#######
#######
"),
            "196"
        );
    }

    #[test]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "1115");
    }
}
