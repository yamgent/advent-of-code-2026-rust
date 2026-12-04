const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/04/input.txt");

fn solve_barcode_p1(barcode: &str) -> usize {
    let barcode = barcode.chars().collect::<Vec<_>>();
    let mut stack = vec![];

    // using backtracking to find ideal instruction length
    fn solve_inner(
        barcode: &[char],
        mut stack: &mut Vec<char>,
        current_barcode_idx: usize,
        current_stack_traverse_idx: Option<usize>,
    ) -> Option<usize> {
        // if we are at the end, we found the solution!
        if current_barcode_idx == barcode.len() {
            return Some(stack.len());
        }

        match current_stack_traverse_idx {
            // we are not locked into an instruction yet
            None => {
                // since we are not locked, if the instruction character at the start
                // does match our current barcode character, we could lock it in
                if !stack.is_empty()
                    && (stack[0] == '?'
                        || stack[0] == barcode[current_barcode_idx]
                        || barcode[current_barcode_idx] == '?')
                {
                    let first_is_blank = stack[0] == '?';

                    if first_is_blank {
                        stack[0] = barcode[current_barcode_idx];
                    }

                    // try and lock it in
                    if let Some(answer) = solve_inner(
                        barcode,
                        stack,
                        current_barcode_idx + 1,
                        Some(if stack.len() > 1 { 1 } else { 0 }),
                    ) {
                        // lock in was successful!
                        return Some(answer);
                    }

                    // remember to restore back the stack if not successful
                    if first_is_blank {
                        stack[0] = '?';
                    }
                }

                // no choice but to continue
                stack.push(barcode[current_barcode_idx]);
                return solve_inner(&barcode, &mut stack, current_barcode_idx + 1, None);
            }
            Some(stack_idx) => {
                // can we continue the stack? if so, then continue the stack
                if stack[stack_idx] == '?'
                    || barcode[current_barcode_idx] == '?'
                    || stack[stack_idx] == barcode[current_barcode_idx]
                {
                    let current_stack_idx_is_blank = stack[stack_idx] == '?';

                    if current_stack_idx_is_blank {
                        stack[stack_idx] = barcode[current_barcode_idx];
                    }

                    // try and lock it in
                    if let Some(answer) = solve_inner(
                        barcode,
                        stack,
                        current_barcode_idx + 1,
                        Some((stack_idx + 1) % stack.len()),
                    ) {
                        // lock in was successful!
                        return Some(answer);
                    }

                    // remember to restore back
                    if current_stack_idx_is_blank {
                        stack[stack_idx] = '?';
                    }
                }

                // we cannot traverse the stack further
                return None;
            }
        }
    }

    solve_inner(&barcode, &mut stack, 0, None).expect("valid input should have a solution")
}

fn p1(input: &str) -> String {
    input
        .trim()
        .lines()
        .map(solve_barcode_p1)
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

    const SAMPLE_INPUT: &str = r"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn test_p1_sample() {
        let lines = SAMPLE_INPUT.trim().lines().collect::<Vec<_>>();
        assert_eq!(p1(lines[0]), "3");
        assert_eq!(p1(lines[1]), "2");
        assert_eq!(p1(lines[2]), "5");
        assert_eq!(p1(lines[3]), "4");
        assert_eq!(p1(lines[4]), "1");
        assert_eq!(p1(lines[5]), "1");

        assert_eq!(p1(SAMPLE_INPUT), "16");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "8139");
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
