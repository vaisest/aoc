use rustc_hash::FxHashMap;

const WAYPOINTS: &str = "roygbv";

fn solve_p1(input: String) -> usize {
    let waypoints = WAYPOINTS.chars().collect::<Vec<_>>();
    let mut robot_pos = 0usize;
    let mut result = 0usize;
    for destination in input.chars().filter(|v| *v != '\n') {
        if waypoints[robot_pos] == destination {
            result += waypoints.len();
        }
        while waypoints[robot_pos] != destination {
            result += 1;
            robot_pos += 1;
            if robot_pos >= waypoints.len() {
                robot_pos = 0;
            }
        }
    }
    result
}

pub fn part1(input: String) -> String {
    solve_p1(input).to_string()
}

pub fn part2(input: String) -> String {
    let mut counts: FxHashMap<char, i64> = FxHashMap::default();
    input.chars().filter(|v| !v.is_whitespace()).for_each(|c| {
        *counts.entry(c).or_insert(0) += 1;
    });

    // when we arrive to a waypoint, the optimal move is always to loop to it
    // until we have consumed all of those waypoints from the input. this is
    // done n-1 times to include that we consume one waypoint to move to it.
    // then we use the p1 solution on the reverse order of waypoints to include
    // traveling to the waypoints.

    let mut result = 0i64;
    let long_iter_order = "vbgyo".to_string();
    // traveling to the waypoint means we do 1 less round trip
    for c in long_iter_order.chars() {
        counts.entry(c).and_modify(|v| *v -= 1);
    }
    for c in WAYPOINTS.chars() {
        result += 6 * counts.get(&c).unwrap_or(&0);
    }
    let p1_input = long_iter_order
        .chars()
        .filter(|v| counts.contains_key(v))
        .collect();
    result += solve_p1(p1_input) as i64;

    result.to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample_p1() {
        use super::part1;

        let input = "roygbv".to_string();
        assert_eq!(part1(input), "11");

        let input = "vbgyor".to_string();
        assert_eq!(part1(input), "30");

        let input = "vvvvvv".to_string();
        assert_eq!(part1(input), "35");
    }

    #[test]
    fn sample_p2() {
        use super::part2;

        let input = "rybryb".to_string();
        assert_eq!(part2(input), "32");

        let input = "vrvbvg".to_string();
        assert_eq!(part2(input), "33");

        let input = "groovyyoyo".to_string();
        assert_eq!(part2(input), "55");

        let input = "roygbvroygbvroygbv".to_string();
        assert_eq!(part2(input), "103");
    }
}
