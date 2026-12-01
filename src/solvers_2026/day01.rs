use std::{println, vec};

fn get_sorted(input: String) -> Vec<(i32, i32)> {
    let mut counts = (0..1000).map(|v| (0, v)).collect::<Vec<_>>();
    input
        .lines()
        .for_each(|v| counts[v.parse::<usize>().expect("not a number")].0 += 1);
    counts.sort_by_key(|v| v.0);
    counts
}

pub fn part1(input: String) -> String {
    let counts = get_sorted(input);
    let result = counts[999].1 * counts[998].1 * counts[997].1;
    result.to_string()
}

pub fn part2(input: String) -> String {
    let counts = get_sorted(input);
    let mut first_idx = 0;
    while counts[first_idx].0 == 0 {
        first_idx += 1;
    }
    let result = counts[first_idx].1 * counts[first_idx + 1].1 * counts[first_idx + 2].1;
    result.to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample_p1() {
        use super::part1;

        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        .to_string();
        assert_eq!(part1(input), "186276");
    }

    #[test]
    fn sample_p2() {
        use super::part2;

        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        .to_string();
        assert_eq!(part2(input), "193050");
    }
}
