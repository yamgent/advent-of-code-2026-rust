use std::collections::HashMap;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/01/input.txt");

fn p1(input: &str) -> String {
    let mut entries = input
        .trim()
        .lines()
        .map(|x| x.parse::<i32>().unwrap())
        .fold(HashMap::<_, usize>::new(), |mut acc, id| {
            *acc.entry(id).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<(_, _)>>();

    entries.sort_by(|a, b| a.1.cmp(&b.1).reverse());

    entries
        .into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product::<i32>()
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
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_p1_sample() {
        assert_eq!(p1(SAMPLE_INPUT), "186276");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "225441216");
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
