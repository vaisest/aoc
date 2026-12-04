use std::{dbg, println};

#[derive(PartialEq, Eq, Debug)]
enum Element {
    Forest,
    Empty,
}

pub fn part1(input: String) -> String {
    let arr = input
        .lines()
        .map(|line| {
            line.chars()
                .filter_map(|c| match c {
                    '#' => Some(Element::Forest),
                    '.' => Some(Element::Empty),
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let width = arr[0].len();
    let height = arr.len();
    let mut result = 0u64;
    // iterate through top left corner spots and try sizes starting from 1
    for y1 in 0..height {
        for x1 in 0..width {
            if arr[y1][x1] == Element::Forest {
                for forest_size in 1..(height - y1).min(width - x1) {
                    if arr[y1 + forest_size][x1] == Element::Forest
                        && arr[y1][x1 + forest_size] == Element::Forest
                        && arr[y1 + forest_size][x1 + forest_size] == Element::Forest
                    {
                        result += 1;
                    }
                }
            }
        }
    }
    result.to_string()
}

pub fn part2(input: String) -> String {
    "-1".to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample_p1() {
        use super::part1;

        let input = "#...#
.....
.....
.....
#...#"
            .to_string();
        assert_eq!(part1(input), "1");

        let input = ".#..#
.....
.....
.#..#
....."
            .to_string();
        assert_eq!(part1(input), "1");

        let input = ".....
.....
.##..
.##..
....."
            .to_string();
        assert_eq!(part1(input), "1");

        let input = "#.###
.##.#
##.##
.#.#.
.##.#"
            .to_string();
        assert_eq!(part1(input), "1");

        let input = "#..#
.##.
.##.
#..#"
            .to_string();
        assert_eq!(part1(input), "2");

        let input = "#...#
.....
..#.#
.....
#.#.#"
            .to_string();
        assert_eq!(part1(input), "2");

        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            .to_string();
        assert_eq!(part1(input), "2");

        let input = ".##..
.##.#
.....
#.##.
..##."
            .to_string();
        assert_eq!(part1(input), "2");

        let input = "#.#.#
.....
#.#.#
.....
#.#.#"
            .to_string();
        assert_eq!(part1(input), "5");

        let input = "#####
#####
#####
#####
#####"
            .to_string();
        assert_eq!(part1(input), "30");
    }

    #[test]
    fn sample_p2() {
        use super::part2;

        let input = "#...#
.....
.....
.....
#...#"
            .to_string();
        assert_eq!(part2(input), "1");

        let input = ".#...
....#
.....
#....
...#."
            .to_string();
        assert_eq!(part2(input), "1");

        let input = "..#..
.....
#...#
.....
..#.."
            .to_string();
        assert_eq!(part2(input), "1");

        let input = "....#..
.......
#......
.......
......#
.......
..#...."
            .to_string();
        assert_eq!(part2(input), "1");

        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            .to_string();
        assert_eq!(part2(input), "6");

        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            .to_string();
        assert_eq!(part2(input), "6");

        let input = "#.###
.##.#
##.##
.#.#.
.##.#"
            .to_string();
        assert_eq!(part2(input), "5");

        let input = "#######
#######
#######
#######
#######
#######
#######"
            .to_string();
        assert_eq!(part2(input), "196");
    }
}
