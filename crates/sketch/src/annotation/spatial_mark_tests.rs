// SPDX-License-Identifier: GPL-2.0-only
use super::part_of;

#[test]
fn a_part_of_a_path_counts_its_length_and_not_its_corners() {
    let path = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 3.0, 0.0]];
    assert_eq!(part_of(&path, 0.5), Some([1.0, 1.0, 0.0]));
    assert_eq!(part_of(&path, 0.25), Some([1.0, 0.0, 0.0]));
    assert_eq!(part_of(&path[..1], 0.5), Some([0.0; 3]));
    assert_eq!(part_of(&[], 0.5), None);
}
