use std::collections::HashMap;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/02/input.txt");

fn p1(input: &str) -> String {
    let map = "roygbv"
        .chars()
        .enumerate()
        .map(|(pos, ch)| (ch, pos))
        .collect::<HashMap<_, _>>();

    input
        .trim()
        .chars()
        .fold((0, 0), |(total_distance, current_pos), ch| {
            let new_pos = *map.get(&ch).expect("valid input so entry must exist");
            let new_total_distance = total_distance
                + if new_pos > current_pos {
                    new_pos - current_pos
                } else {
                    map.len() - current_pos + new_pos
                };

            (new_total_distance, new_pos)
        })
        .0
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
        assert_eq!(p1("obbvb"), "16");
        assert_eq!(p1("roygbv"), "11");
        assert_eq!(p1("vbgyor"), "30");
        assert_eq!(p1("vvvvvv"), "35");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "3337");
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
