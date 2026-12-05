use std::collections::HashSet;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/05/input.txt");

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl Button {
    fn parse_all(input: &str) -> Vec<Self> {
        input.split_whitespace().map(Self::parse).collect()
    }

    fn parse(text: &str) -> Self {
        let text = text.trim().replace("[", "").replace("]", "");

        if text
            .chars()
            .next()
            .expect("input shouldn't have empty buttons")
            .is_ascii_digit()
            && !text.contains("->")
        {
            Self::Append(text.parse().expect("input is valid so should be a number"))
        } else if let Some(number) = text.strip_prefix("*") {
            Self::Multiply(
                number
                    .parse()
                    .expect("input is valid so should be a number"),
            )
        } else if let Some(number) = text.strip_prefix("/") {
            Self::Divide(
                number
                    .parse()
                    .expect("input is valid so should be a number"),
            )
        } else if text.contains("->") {
            let (a, b) = text
                .split_once("->")
                .expect("input is valid so should have two parts");
            Self::Replace(
                a.parse().expect("input is valid so should be a number"),
                b.parse().expect("input is valid so should be a number"),
            )
        } else if text == "oct" {
            Self::Octal
        } else if text == "bksp" {
            Self::Backspace
        } else {
            panic!("Invalid input encountered.");
        }
    }

    fn on_press(&self, screen: i32) -> i32 {
        match self {
            Button::Append(val) => {
                // only works if val is one digit
                assert!(*val < 10);
                screen * 10 + *val
            }
            Button::Multiply(val) => screen * *val,
            Button::Divide(val) => screen / *val,
            Button::Replace(a, b) => screen
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("still a number"),
            Button::Octal => format!("{:o}", screen)
                .parse()
                .expect("octal formatter should be correct"),
            Button::Backspace => screen / 10,
        }
    }

    fn on_press_p2(&self, screen: i32) -> i32 {
        let final_result = self.on_press(screen);
        if final_result > 9999 {
            screen
        } else {
            final_result
        }
    }
}

fn p1(input: &str) -> String {
    let buttons = Button::parse_all(input);

    let mut all_numbers = HashSet::new();

    buttons.iter().for_each(|a| {
        let a_val = a.on_press(0);
        all_numbers.insert(a_val);

        buttons.iter().for_each(|b| {
            let b_val = b.on_press(a_val);
            all_numbers.insert(b_val);

            buttons.iter().for_each(|c| {
                let c_val = c.on_press(b_val);
                all_numbers.insert(c_val);
            });
        });
    });

    all_numbers.iter().sum::<i32>().to_string()
}

fn p2(input: &str) -> String {
    let buttons = Button::parse_all(input);

    let mut all_numbers = HashSet::new();

    let mut next_to_process = vec![];

    all_numbers.insert(0);
    next_to_process.push(0);

    while let Some(number) = next_to_process.pop() {
        buttons.iter().for_each(|button| {
            let result = button.on_press_p2(number);
            if !all_numbers.contains(&result) {
                all_numbers.insert(result);
                next_to_process.push(result);
            }
        });
    }

    all_numbers.iter().sum::<i32>().to_string()
}

fn main() {
    println!("{}", p1(ACTUAL_INPUT));
    println!("{}", p2(ACTUAL_INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = r"[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_p1_sample() {
        assert_eq!(
            [Button::Append(9), Button::Octal]
                .into_iter()
                .fold(0, |acc, current| current.on_press(acc)),
            11
        );
        assert_eq!(
            [Button::Append(9), Button::Octal, Button::Backspace]
                .into_iter()
                .fold(0, |acc, current| current.on_press(acc)),
            1
        );
        assert_eq!(Button::Replace(0, 1).on_press(0), 1);

        assert_eq!(p1(SAMPLE_INPUT), "4268");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "27797");
    }

    #[test]
    fn test_p2_sample() {
        assert_eq!(p2(SAMPLE_INPUT), "35332647");
    }

    #[test]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "37974037");
    }
}
