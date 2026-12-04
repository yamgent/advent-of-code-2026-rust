const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/04/input.txt");

// this is solving the problem by calling the function recursively
// but for part 2 (which uses the same algorithm), this will cause
// a call stack overflow
fn solve_barcode_recursive(barcode: &str) -> usize {
    let barcode = barcode.chars().collect::<Vec<_>>();
    let mut instructions = vec![];

    // using backtracking to find ideal instruction length
    fn solve_inner(
        barcode: &[char],
        mut instructions: &mut Vec<char>,
        current_barcode_idx: usize,
        current_instructions_traverse_idx: Option<usize>,
    ) -> Option<usize> {
        // if we are at the end, we found the solution!
        if current_barcode_idx == barcode.len() {
            return Some(instructions.len());
        }

        match current_instructions_traverse_idx {
            // we are not locked into an instruction yet
            None => {
                // since we are not locked, if the instruction character at the start
                // does match our current barcode character, we could lock it in
                if !instructions.is_empty()
                    && (instructions[0] == '?'
                        || instructions[0] == barcode[current_barcode_idx]
                        || barcode[current_barcode_idx] == '?')
                {
                    let first_is_blank = instructions[0] == '?';

                    if first_is_blank {
                        instructions[0] = barcode[current_barcode_idx];
                    }

                    // try and lock it in
                    if let Some(answer) = solve_inner(
                        barcode,
                        instructions,
                        current_barcode_idx + 1,
                        Some(if instructions.len() > 1 { 1 } else { 0 }),
                    ) {
                        // lock in was successful!
                        return Some(answer);
                    }

                    // remember to restore back the instructions if not successful
                    if first_is_blank {
                        instructions[0] = '?';
                    }
                }

                // no choice but to continue
                instructions.push(barcode[current_barcode_idx]);
                return solve_inner(&barcode, &mut instructions, current_barcode_idx + 1, None);
            }
            Some(instruction_idx) => {
                // can we continue the instruction? if so, then continue the instruction
                if instructions[instruction_idx] == '?'
                    || barcode[current_barcode_idx] == '?'
                    || instructions[instruction_idx] == barcode[current_barcode_idx]
                {
                    let current_instruction_idx_is_blank = instructions[instruction_idx] == '?';

                    if current_instruction_idx_is_blank {
                        instructions[instruction_idx] = barcode[current_barcode_idx];
                    }

                    // try and lock it in
                    if let Some(answer) = solve_inner(
                        barcode,
                        instructions,
                        current_barcode_idx + 1,
                        Some((instruction_idx + 1) % instructions.len()),
                    ) {
                        // lock in was successful!
                        return Some(answer);
                    }

                    // remember to restore back
                    if current_instruction_idx_is_blank {
                        instructions[instruction_idx] = '?';
                    }
                }

                // we cannot traverse the instructions further
                return None;
            }
        }
    }

    solve_inner(&barcode, &mut instructions, 0, None).expect("valid input should have a solution")
}

fn p1(input: &str) -> String {
    input
        .trim()
        .lines()
        .map(solve_barcode_recursive)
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
        const SAMPLE_INPUT: &str = r"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

        let lines = SAMPLE_INPUT.trim().lines().collect::<Vec<_>>();
        assert_eq!(solve_barcode_recursive(lines[0]), 3);
        assert_eq!(solve_barcode_recursive(lines[1]), 2);
        assert_eq!(solve_barcode_recursive(lines[2]), 5);
        assert_eq!(solve_barcode_recursive(lines[3]), 4);
        assert_eq!(solve_barcode_recursive(lines[4]), 1);
        assert_eq!(solve_barcode_recursive(lines[5]), 1);

        assert_eq!(p1(SAMPLE_INPUT), "16");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "8139");
    }

    #[test]
    fn test_p2_sample() {
        const SAMPLE_INPUT: &str = r"";
        assert_eq!(p2(SAMPLE_INPUT), "");
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "");
    }
}
