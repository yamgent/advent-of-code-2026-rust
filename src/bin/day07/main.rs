use std::{collections::HashMap, sync::LazyLock};

use regex::Regex;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/07/input.txt");

static INST_AT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\w+) is at (\d+),(\d+)").expect("valid regex"));
static INST_REL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\w+) is ([\+\-]\d+),([\+\-]\d+) from (\w+)").expect("valid regex")
});
static INST_BET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\w+) is between (\w+) and (\w+)").expect("valid regex"));

enum InstructionType {
    At(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
}

struct Instruction {
    location: String,
    ty: InstructionType,
}

impl Instruction {
    fn parse_all(input: &str) -> Vec<Self> {
        input.trim().lines().map(Self::parse).collect()
    }

    fn parse(line: &str) -> Self {
        if let Some(caps) = INST_AT.captures(line) {
            Self {
                location: caps[1].to_string(),
                ty: InstructionType::At(
                    caps[2].parse().expect("a number"),
                    caps[3].parse().expect("a number"),
                ),
            }
        } else if let Some(caps) = INST_REL.captures(line) {
            Self {
                location: caps[1].to_string(),
                ty: InstructionType::Relative(
                    caps[4].to_string(),
                    caps[2].parse().expect("a number"),
                    caps[3].parse().expect("a number"),
                ),
            }
        } else if let Some(caps) = INST_BET.captures(line) {
            Self {
                location: caps[1].to_string(),
                ty: InstructionType::Between(caps[2].to_string(), caps[3].to_string()),
            }
        } else {
            panic!("Invalid instruction {}", line);
        }
    }
}

fn p1(input: &str) -> String {
    let instructions = Instruction::parse_all(input)
        .into_iter()
        .map(|inst| (inst.location, inst.ty))
        .collect::<HashMap<_, _>>();

    let mut coords = HashMap::new();

    fn get(
        instructions: &HashMap<String, InstructionType>,
        coords: &mut HashMap<String, (i32, i32)>,
        location: String,
    ) -> (i32, i32) {
        if let Some(val) = coords.get(&location) {
            return *val;
        }

        let ty = instructions.get(&location).expect("valid location");
        match ty {
            InstructionType::At(x, y) => {
                coords.insert(location, (*x, *y));
                (*x, *y)
            }
            InstructionType::Relative(loc, dx, dy) => {
                let loc = get(instructions, coords, loc.to_string());
                (loc.0 + dx, loc.1 + dy)
            }
            InstructionType::Between(a, b) => {
                let a = get(instructions, coords, a.to_string());
                let b = get(instructions, coords, b.to_string());
                ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
            }
        }
    }

    let shovel = get(&instructions, &mut coords, "SHOVEL".to_string());
    format!("{},{}", shovel.0, shovel.1)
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
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_p1_sample() {
        assert_eq!(p1(SAMPLE_INPUT), "10185,13797");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "11866,13526");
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
