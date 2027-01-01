// SPDX-License-Identifier: GPL-2.0-only
use super::vector_in;

#[test]
fn a_prompt_gives_its_three_numbers() {
    let prompt = "Enter X, Y or Z for axis. Vector: (0.442 0.879 -0.176)";
    assert_eq!(vector_in(prompt), Some([0.442, 0.879, -0.176]));
    assert_eq!(vector_in("Vector: (0.442 0.879)"), None);
}
