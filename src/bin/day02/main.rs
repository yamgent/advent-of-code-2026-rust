use std::{collections::HashMap, sync::LazyLock};

const ACTUAL_INPUT: &str = include_str!("../../../actual_inputs/2026/02/input.txt");

const MAP_RAW: &str = "roygbv";
static MAP: LazyLock<Vec<char>> = LazyLock::new(|| MAP_RAW.chars().collect::<Vec<_>>());
static MAP_LOOKUP: LazyLock<HashMap<char, usize>> = LazyLock::new(|| {
    MAP.iter()
        .enumerate()
        .map(|(pos, ch)| (*ch, pos))
        .collect::<HashMap<_, _>>()
});

struct TravelInfo {
    new_pos: usize,
    distance_travelled: usize,
}

fn goto_next_waypoint(current_pos: usize, next_ch: char) -> Result<TravelInfo, ()> {
    let Some(&new_pos) = MAP_LOOKUP.get(&next_ch) else {
        return Err(());
    };

    let distance_travelled = if new_pos > current_pos {
        new_pos - current_pos
    } else {
        MAP_LOOKUP.len() - current_pos + new_pos
    };

    Ok(TravelInfo {
        new_pos,
        distance_travelled,
    })
}

fn p1(input: &str) -> String {
    input
        .trim()
        .chars()
        .fold((0, 0), |(total_distance, current_pos), ch| {
            let travel_info =
                goto_next_waypoint(current_pos, ch).expect("valid input so must be visitable");
            let new_total_distance = total_distance + travel_info.distance_travelled;

            (new_total_distance, travel_info.new_pos)
        })
        .0
        .to_string()
}

fn p2(input: &str) -> String {
    let counter = input
        .trim()
        .chars()
        .fold(HashMap::<_, usize>::new(), |mut acc, ch| {
            *acc.entry(ch).or_default() += 1;
            acc
        });

    // we cannot use `MAP_RAW` here because `MAP_RAW.chars().skip(1).rev()` does not compile:
    // `Skip<I>` is only a `DoubleEndedIterator` if `I` is also an `ExactSizeIterator`, and
    // `Chars` is not an `ExactSizeIterator` (UTF-8 is variable-width, so its length isn't known in O(1)).
    MAP.iter()
        .take(1)
        .chain(MAP.iter().skip(1).rev())
        .fold((0, 0), |(current_pos, total_distance), ch| {
            let count = *counter.get(ch).unwrap_or(&0);

            if count > 0 {
                let advance =
                    goto_next_waypoint(current_pos, *ch).expect("valid input so must be visitable");
                let new_distance =
                    total_distance + advance.distance_travelled + (MAP.len() * (count - 1));
                (advance.new_pos, new_distance)
            } else {
                (current_pos, total_distance)
            }
        })
        .1
        .to_string()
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
        assert_eq!(p1("obbvb"), "16");
        assert_eq!(p1("roygbv"), "11");
        assert_eq!(p1("vbgyor"), "30");
        assert_eq!(p1("vvvvvv"), "35");
    }

    #[test]
    fn test_p1_actual() {
        assert_eq!(p1(ACTUAL_INPUT), "3337");
    }

    #[test]
    fn test_p2_sample() {
        assert_eq!(p2("rybryb"), "32"); // rrbbyy
        assert_eq!(p2("vrvbvg"), "33"); // rvvvbg
        assert_eq!(p2("groovyyoyo"), "55");
        assert_eq!(p2("roygbvroygbvroygbv"), "103");
    }

    #[test]
    fn test_p2_actual() {
        assert_eq!(p2(ACTUAL_INPUT), "5539");
    }
}
