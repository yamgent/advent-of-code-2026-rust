use std::collections::HashMap;

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/04/input.txt");

fn solve_barcode(barcode: &str) -> usize {
    fn lock_in(
        barcode: &[char],
        instructions_len: usize,
        mut unknown_fillins: HashMap<usize, char>,
    ) -> bool {
        (instructions_len..barcode.len()).all(|barcode_idx| {
            let instruction_idx = (barcode_idx - instructions_len) % instructions_len;

            if barcode[barcode_idx] == '?'
                || (barcode[instruction_idx] == '?'
                    && unknown_fillins.get(&instruction_idx) == Some(&barcode[barcode_idx]))
                || barcode[instruction_idx] == barcode[barcode_idx]
            {
                true
            } else if barcode[instruction_idx] == '?'
                && !unknown_fillins.contains_key(&instruction_idx)
            {
                unknown_fillins.insert(instruction_idx, barcode[barcode_idx]);
                true
            } else {
                false
            }
        })
    }

    let barcode = barcode.chars().collect::<Vec<_>>();

    (1..barcode.len())
        .find(|instructions_len| lock_in(&barcode, *instructions_len, HashMap::new()))
        .unwrap_or(barcode.len())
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
