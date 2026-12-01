use std::collections::HashMap;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/01/input.txt");

enum IdSelect {
    Biggest,
    Smallest,
}

fn solve(input: &str, id_select: IdSelect) -> String {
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

    entries.sort_by(|a, b| match id_select {
        IdSelect::Biggest => a.1.cmp(&b.1).reverse(),
        IdSelect::Smallest => a.1.cmp(&b.1),
    });

    entries
        .into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product::<i32>()
        .to_string()
}

fn p1(input: &str) -> String {
    solve(input, IdSelect::Biggest)
}

fn p2(input: &str) -> String {
    solve(input, IdSelect::Smallest)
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
        assert_eq!(p2(SAMPLE_INPUT), "193050");
    }

    #[test]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "62025920");
    }
}
