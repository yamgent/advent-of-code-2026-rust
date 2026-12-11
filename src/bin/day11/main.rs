use std::collections::HashSet;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/11/input.txt");

type RevResult = HashSet<i64>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    Less(i64), // acc < i64
    More(i64), // acc > i64
}

impl Condition {
    fn check(&self, acc: i64) -> bool {
        match self {
            Condition::Less(val) => acc < *val,
            Condition::More(val) => acc > *val,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstructionTy {
    Add(i64), // acc + i64
    Sub(i64), // i64 - acc
}

impl InstructionTy {
    fn execute(&self, acc: i64) -> i64 {
        match self {
            InstructionTy::Add(val) => acc + *val,
            InstructionTy::Sub(val) => *val - acc,
        }
    }

    fn rev_execute(&self, acc: i64) -> i64 {
        match self {
            InstructionTy::Add(val) => acc - *val,
            InstructionTy::Sub(val) => *val - acc,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    ty: InstructionTy,
    condition: Option<Condition>,
}

impl Instruction {
    fn parse_all(input: &str) -> Vec<Self> {
        input.trim().lines().map(Self::parse).collect()
    }

    fn parse(line: &str) -> Self {
        let mut inst = line
            .trim()
            .split_once(" = ")
            .expect("input is well formatted")
            .1;
        let mut condition = None;

        if inst.contains(" if ") {
            let (left, right) = inst
                .trim()
                .split_once(" if ")
                .expect("input is well formatted");
            inst = left;

            condition = if right.contains(" < ") {
                Some(Condition::Less(
                    right
                        .split_once(" < ")
                        .expect("input is well formatted")
                        .1
                        .parse()
                        .expect("input is well formatted"),
                ))
            } else {
                Some(Condition::More(
                    right
                        .split_once(" > ")
                        .expect("input is well formatted")
                        .1
                        .parse()
                        .expect("input is well formatted"),
                ))
            }
        }

        let ty = if inst.contains(" + ") {
            InstructionTy::Add(
                inst.split_once(" + ")
                    .expect("input is well formatted")
                    .1
                    .parse()
                    .expect("input is well formatted"),
            )
        } else {
            InstructionTy::Sub(
                inst.split_once(" - ")
                    .expect("input is well formatted")
                    .0
                    .parse()
                    .expect("input is well formatted"),
            )
        };

        Self { ty, condition }
    }

    fn execute(&self, acc: i64) -> i64 {
        if let Some(cond) = self.condition
            && !cond.check(acc)
        {
            acc
        } else {
            self.ty.execute(acc)
        }
    }

    fn rev_execute(&self, acc: RevResult) -> RevResult {
        acc.into_iter()
            .flat_map(|val| {
                let result = self.ty.rev_execute(val);

                if let Some(cond) = self.condition {
                    if !cond.check(result) {
                        // impossible to do result -> val
                        // check if val -> val
                        if !cond.check(val) { vec![val] } else { vec![] }
                    } else {
                        // check if val -> val
                        if !cond.check(val) {
                            vec![result, val]
                        } else {
                            vec![result]
                        }
                    }
                } else {
                    vec![result]
                }
            })
            .collect()
    }
}

fn p1(input: &str) -> String {
    Instruction::parse_all(input)
        .into_iter()
        .fold(2026, |acc, inst| inst.execute(acc))
        .to_string()
}

fn p2(input: &str) -> String {
    Instruction::parse_all(input)
        .into_iter()
        .rev()
        .fold([2026].into_iter().collect::<RevResult>(), |acc, inst| {
            inst.rev_execute(acc)
        })
        .len()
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
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_p1_sample() {
        assert_eq!(p1(SAMPLE_INPUT), "3545");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "14666648");
    }

    #[test]
    fn test_p2_rev_execute() {
        fn rev_result_new(vals: &[i64]) -> RevResult {
            vals.iter().copied().collect()
        }

        // PART 1: NO CONDITIONS
        // acc = acc + 2
        {
            let instruction = Instruction {
                ty: InstructionTy::Add(2),
                condition: None,
            };

            assert_eq!(
                instruction.rev_execute(rev_result_new(&[100])),
                rev_result_new(&[98])
            );
        }

        // acc = 300 - acc
        {
            let instruction = Instruction {
                ty: InstructionTy::Sub(300),
                condition: None,
            };

            assert_eq!(
                instruction.rev_execute(rev_result_new(&[100])),
                rev_result_new(&[200])
            );
        }

        // PART 2: CONDITION (WITH ADDITION)
        // acc = acc + 2 if acc > 100
        {
            let instruction = Instruction {
                ty: InstructionTy::Add(2),
                condition: Some(Condition::More(100)),
            };

            assert_eq!(
                instruction.rev_execute(rev_result_new(&[99])),
                rev_result_new(&[99])
            );
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[100])),
                rev_result_new(&[100])
            );
            // backwards from 101 is impossible
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[101])),
                rev_result_new(&[])
            );
            // backwards from 102 is impossible
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[102])),
                rev_result_new(&[])
            );
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[103])),
                rev_result_new(&[101])
            );
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[104])),
                rev_result_new(&[102])
            );
        }

        // acc = acc + 2 if acc < 100
        {
            let instruction = Instruction {
                ty: InstructionTy::Add(2),
                condition: Some(Condition::Less(100)),
            };

            assert_eq!(
                instruction.rev_execute(rev_result_new(&[99])),
                rev_result_new(&[97])
            );
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[100])),
                rev_result_new(&[98, 100])
            );
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[101])),
                rev_result_new(&[99, 101])
            );
            assert_eq!(
                instruction.rev_execute(rev_result_new(&[102])),
                rev_result_new(&[102])
            );
        }
    }

    #[test]
    fn test_p2_sample() {
        assert_eq!(p2(SAMPLE_INPUT), "40");
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "");
    }
}
