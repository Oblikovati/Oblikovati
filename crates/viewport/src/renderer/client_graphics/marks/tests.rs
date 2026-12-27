// SPDX-License-Identifier: GPL-2.0-only
//! The shapes of the point marks.

use super::*;

fn drawn(mark: Mark) -> Vec<String> {
    let row = |y: i32| {
        let cell = |x: i32| covers(mark, [f64::from(x), f64::from(y)], 3.);
        (-3..=3).map(|x| if cell(x) { '#' } else { '.' }).collect()
    };
    (-3..=3).map(row).collect()
}

#[test]
fn each_mark_has_its_own_picture() {
    assert_eq!(
        drawn(Mark::Plus)[..4],
        ["...#...", "...#...", "...#...", "#######"]
    );
    assert_eq!(
        drawn(Mark::Cross)[..4],
        ["#.....#", ".#...#.", "..#.#..", "...#..."]
    );
    assert_eq!(drawn(Mark::Square)[1..3], ["#######", "##...##"]);
    assert_eq!(
        drawn(Mark::Dot)[..4],
        ["...#...", ".#####.", ".#####.", "#######"]
    );
    let circle = drawn(Mark::Circle);
    assert_eq!(
        (circle[0].as_str(), circle[3].as_str()),
        ("...#...", "##...##")
    );
}
