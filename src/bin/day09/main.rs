use std::{collections::HashSet, fmt::Display};

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/09/input.txt");

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum WorldCell {
    Empty,
    Obstruct,
    TraceLeftRight,
    TraceUpDown,
    TraceF,
    Trace7,
    TraceL,
    TraceJ,
}

#[derive(PartialEq, Eq, Debug)]
struct World {
    cells: Vec<Vec<WorldCell>>,
}

impl World {
    fn parse(input: &str) -> Self {
        Self {
            cells: input
                .trim()
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' => WorldCell::Empty,
                            '#' => WorldCell::Obstruct,
                            '-' => WorldCell::TraceLeftRight,
                            '|' => WorldCell::TraceUpDown,
                            'F' => WorldCell::TraceF,
                            '7' => WorldCell::Trace7,
                            'L' => WorldCell::TraceL,
                            'J' => WorldCell::TraceJ,
                            _ => panic!("Unknown character {}", ch),
                        })
                        .collect()
                })
                .collect(),
        }
    }

    fn get(&self, pos: (i32, i32)) -> WorldCell {
        if pos.0 < 0
            || pos.0 as usize >= self.cells.len()
            || pos.1 < 0
            || pos.1 as usize >= self.cells[pos.0 as usize].len()
        {
            WorldCell::Obstruct
        } else {
            self.cells[pos.0 as usize][pos.1 as usize]
        }
    }

    fn set(&mut self, pos: (i32, i32), cell: WorldCell) {
        self.cells[pos.0 as usize][pos.1 as usize] = cell;
    }

    fn deduce_p1(&self, pos: (i32, i32)) -> Option<WorldCell> {
        if self.get(pos) != WorldCell::Empty {
            return None;
        }

        let left = self.get((pos.0, pos.1 - 1));
        let right = self.get((pos.0, pos.1 + 1));
        let up = self.get((pos.0 - 1, pos.1));
        let down = self.get((pos.0 + 1, pos.1));

        let left_connect = matches!(
            left,
            WorldCell::TraceLeftRight | WorldCell::TraceF | WorldCell::TraceL
        );
        let right_connect = matches!(
            right,
            WorldCell::TraceLeftRight | WorldCell::Trace7 | WorldCell::TraceJ
        );
        let up_connect = matches!(
            up,
            WorldCell::TraceUpDown | WorldCell::TraceF | WorldCell::Trace7
        );
        let down_connect = matches!(
            down,
            WorldCell::TraceUpDown | WorldCell::TraceL | WorldCell::TraceJ
        );

        let left_blocked = !left_connect && !matches!(left, WorldCell::Empty);
        let right_blocked = !right_connect && !matches!(right, WorldCell::Empty);
        let up_blocked = !up_connect && !matches!(up, WorldCell::Empty);
        let down_blocked = !down_connect && !matches!(down, WorldCell::Empty);

        if up_blocked && down_blocked {
            Some(WorldCell::TraceLeftRight)
        } else if left_blocked && right_blocked {
            Some(WorldCell::TraceUpDown)
        } else if left_blocked && up_blocked {
            Some(WorldCell::TraceF)
        } else if right_blocked && up_blocked {
            Some(WorldCell::Trace7)
        } else if left_blocked && down_blocked {
            Some(WorldCell::TraceL)
        } else if right_blocked && down_blocked {
            Some(WorldCell::TraceJ)
        } else if left_connect && right_connect {
            Some(WorldCell::TraceLeftRight)
        } else if up_connect && down_connect {
            Some(WorldCell::TraceUpDown)
        } else if right_connect && down_connect {
            Some(WorldCell::TraceF)
        } else if left_connect && down_connect {
            Some(WorldCell::Trace7)
        } else if right_connect && up_connect {
            Some(WorldCell::TraceL)
        } else if left_connect && up_connect {
            Some(WorldCell::TraceJ)
        } else {
            None
        }
    }
}

impl Display for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.cells
            .iter()
            .map(|row| {
                row.iter()
                    .map(|tile| match tile {
                        WorldCell::Empty => write!(f, " "),
                        WorldCell::Obstruct => write!(f, "\u{2589}"),
                        WorldCell::TraceLeftRight => write!(f, "\u{2501}"),
                        WorldCell::TraceUpDown => write!(f, "\u{2503}"),
                        WorldCell::TraceF => write!(f, "\u{250f}"),
                        WorldCell::Trace7 => write!(f, "\u{2513}"),
                        WorldCell::TraceL => write!(f, "\u{2517}"),
                        WorldCell::TraceJ => write!(f, "\u{251b}"),
                    })
                    .find(|res| res.is_err())
                    .unwrap_or_else(|| writeln!(f))
            })
            .find(|res| res.is_err())
            .unwrap_or(Result::Ok(()))
    }
}

fn fix_by_deduction_p1(mut world: World) -> World {
    let mut cur_to_visit = world
        .cells
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, cell)| **cell == WorldCell::Empty)
                .map(|(c, _)| (r as i32, c as i32))
                .collect::<Vec<_>>()
        })
        .collect::<HashSet<_>>();

    let mut next_to_visit = HashSet::new();

    while !cur_to_visit.is_empty() {
        cur_to_visit.iter().for_each(|pos| {
            if let Some(candidate) = world.deduce_p1(*pos) {
                world.set(*pos, candidate);

                let left = (pos.0, pos.1 - 1);
                let right = (pos.0, pos.1 + 1);
                let up = (pos.0 - 1, pos.1);
                let down = (pos.0 + 1, pos.1);

                if world.get(left) == WorldCell::Empty {
                    next_to_visit.insert(left);
                }
                if world.get(right) == WorldCell::Empty {
                    next_to_visit.insert(right);
                }
                if world.get(up) == WorldCell::Empty {
                    next_to_visit.insert(up);
                }
                if world.get(down) == WorldCell::Empty {
                    next_to_visit.insert(down);
                }
            }
        });

        cur_to_visit = next_to_visit;
        next_to_visit = HashSet::new();
    }

    world
}

fn compute_print_time_p1(world: World) -> usize {
    world.cells.iter().enumerate().fold(0, |acc, (r, row)| {
        acc + row.iter().enumerate().fold(0, |acc, (c, cell)| {
            let pos_factor = 1 + r + c * 1000;
            acc + match cell {
                WorldCell::Empty | WorldCell::Obstruct => 0,
                WorldCell::TraceLeftRight => 3 * pos_factor,
                WorldCell::TraceUpDown => 2 * pos_factor,
                WorldCell::TraceF => 5 * pos_factor,
                WorldCell::Trace7 => 7 * pos_factor,
                WorldCell::TraceL => 11 * pos_factor,
                WorldCell::TraceJ => 13 * pos_factor,
            }
        })
    })
}

fn p1(input: &str) -> String {
    compute_print_time_p1(fix_by_deduction_p1(World::parse(input))).to_string()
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

    const SAMPLE_1: &str = r"
...#..
......
F...F.
L..7..
......
...#..
";

    const SAMPLE_2: &str = r"
F-7
|#|
L-J
";

    const SAMPLE_3: &str = r"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn test_p1_fix() {
        assert_eq!(
            fix_by_deduction_p1(World::parse(SAMPLE_1)),
            World::parse(
                r"
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"
            )
        );
        assert_eq!(
            fix_by_deduction_p1(World::parse(SAMPLE_2)),
            World::parse(
                r"
F-7
|#|
L-J
"
            )
        );
        assert_eq!(
            fix_by_deduction_p1(World::parse(SAMPLE_3)),
            World::parse(
                r"
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"
            )
        );
    }

    #[test]
    fn test_p1_sample() {
        assert_eq!(p1(SAMPLE_1), "290521");
        assert_eq!(p1(SAMPLE_2), "50104");
        assert_eq!(p1(SAMPLE_3), "1853455");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "8151236441");
    }

    #[test]
    fn test_p2_sample() {
        assert_eq!(p2(r""), "");
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "");
    }
}
