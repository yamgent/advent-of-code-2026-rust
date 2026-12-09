const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/08/input.txt");

struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl Input {
    fn parse(input: &str) -> Self {
        let mut input = input.trim().lines();

        let seed = input
            .next()
            .expect("input has 3 lines")
            .split_once(": ")
            .expect("line is 'X: Y'")
            .1
            .to_string();

        let start = input
            .next()
            .expect("input has 3 lines")
            .split_once(": ")
            .expect("line is 'X: Y'")
            .1
            .parse()
            .expect("a number");

        let length = input
            .next()
            .expect("input has 3 lines")
            .split_once(": ")
            .expect("line is 'X: Y'")
            .1
            .parse()
            .expect("a number");

        Self {
            seed,
            start,
            length,
        }
    }
}

fn p1(input: &str) -> String {
    let input = Input::parse(input);
    let mut password = vec![];

    input.seed.chars().for_each(|ch| password.push(ch));

    let mut copy_ptr = 0;
    let mut copy_len = 1;

    while password.len() < input.start + input.length {
        (copy_ptr..(copy_ptr + copy_len))
            .into_iter()
            .rev()
            .for_each(|i| {
                password.push(password[i]);
            });
        copy_ptr += 1;
        copy_len += 1;
    }

    password[input.start - 1..(input.start - 1 + input.length)]
        .iter()
        .collect::<String>()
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
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_p1_sample() {
        assert_eq!(p1(SAMPLE_INPUT), "dceacbed");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "cjnrskcjnpwnrwcj");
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
