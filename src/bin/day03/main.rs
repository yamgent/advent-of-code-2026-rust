use std::collections::HashSet;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/03/input.txt");

fn p1(input: &str) -> String {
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

    let map = input
        .lines()
        .enumerate()
        // TODO: can it be map_reduce and then collect?
        .fold(HashSet::new(), |mut acc, (y, line)| {
            line.chars().enumerate().for_each(|(x, ch)| {
                if ch == '#' {
                    acc.insert((x, y));
                }
            });
            acc
        });

    map.iter()
        .map(|start| {
            let max_inner_size = (size.0 - start.0).min(size.1 - start.1);
            (1..max_inner_size)
                .filter(|inner_size| {
                    let end = (start.0 + inner_size, start.1 + inner_size);

                    map.contains(&end)
                        && map.contains(&(start.0, end.1))
                        && map.contains(&(end.0, start.1))
                })
                .count()
        })
        .sum::<usize>()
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
        assert_eq!(p2(""), "");
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "");
    }
}
