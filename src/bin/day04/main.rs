const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/04/input.txt");

fn solve_barcode(barcode: &str) -> usize {
    fn lock_in(barcode: &[char], mut instructions: Vec<char>, start_barcode_idx: usize) -> bool {
        (start_barcode_idx..barcode.len()).all(|barcode_idx| {
            let instruction_idx = (barcode_idx - start_barcode_idx) % instructions.len();

            if barcode[barcode_idx] == '?' || instructions[instruction_idx] == barcode[barcode_idx]
            {
                true
            } else if instructions[instruction_idx] == '?' {
                instructions[instruction_idx] = barcode[barcode_idx];
                true
            } else {
                false
            }
        })
    }

    let barcode = barcode.chars().collect::<Vec<_>>();

    for current_barcode_idx in 1..barcode.len() {
        // we are not locked into an instruction yet
        // since we are not locked, if the instruction character at the start
        // does match our current barcode character, we could lock it in
        if barcode[current_barcode_idx] == '?' || barcode[0] == barcode[current_barcode_idx] {
            if lock_in(
                &barcode,
                barcode.iter().take(current_barcode_idx).copied().collect(),
                current_barcode_idx,
            ) {
                return current_barcode_idx;
            }
        } else if barcode[0] == '?' {
            let mut final_instructions = barcode
                .iter()
                .take(current_barcode_idx)
                .copied()
                .collect::<Vec<_>>();
            final_instructions[0] = barcode[current_barcode_idx];

            if lock_in(&barcode, final_instructions, current_barcode_idx) {
                return current_barcode_idx;
            }
        }
    }

    return barcode.len();
}

fn p1(input: &str) -> String {
    input
        .trim()
        .lines()
        .map(solve_barcode)
        .sum::<usize>()
        .to_string()
}

fn p2(input: &str) -> String {
    solve_barcode(&input.trim().replace("\r", "").replace("\n", "")).to_string()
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
        assert_eq!(solve_barcode(lines[0]), 3);
        assert_eq!(solve_barcode(lines[1]), 2);
        assert_eq!(solve_barcode(lines[2]), 5);
        assert_eq!(solve_barcode(lines[3]), 4);
        assert_eq!(solve_barcode(lines[4]), 1);
        assert_eq!(solve_barcode(lines[5]), 1);

        assert_eq!(p1(SAMPLE_INPUT), "16");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "8139");
    }

    #[test]
    fn test_p2_sample() {
        const SAMPLE_INPUT: &str = r"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
        assert_eq!(p2(SAMPLE_INPUT), "16");
    }

    #[test]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "1687");
    }
}
