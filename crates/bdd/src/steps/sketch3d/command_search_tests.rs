// SPDX-License-Identifier: GPL-2.0-only
use super::{path_of, rows_with_name, step_names_a_row};
use crate::world::BddWorld;

fn world_with(rows: [&str; 2]) -> BddWorld {
    let mut world = BddWorld::new();
    world.shell.last_search_hits = rows.map(String::from).to_vec();
    world
}

#[test]
fn a_row_gives_the_place_of_its_command() {
    let row = "Fix  (3D Sketch > Constrain > Fix)";
    assert_eq!(path_of(row), Some("3D Sketch > Constrain > Fix"));
    assert_eq!(path_of("Smooth (G2)"), None);
    assert_eq!(path_of("Part1  (copy)"), None);
}

#[test]
fn the_words_of_a_step_select_the_row() {
    let world = world_with(["Fix  (A > Fix)", "Fix  (B > Fix)"]);
    step_names_a_row(
        &world,
        r#"the first command result appears under "A > Fix""#,
    );
    step_names_a_row(&world, r#"the next command result appears under "B > Fix""#);
    step_names_a_row(&world, r#"one additional result path begins with "B > F""#);
    rows_with_name(&world, "Fix", 2);
}

#[test]
fn a_wrong_row_stops_the_step() {
    let refused = |step: &'static str| {
        let check =
            move || step_names_a_row(&world_with(["Fix  (A > Fix)", "Fix  (B > Fix)"]), step);
        std::panic::catch_unwind(check).is_err()
    };
    assert!(refused(
        r#"the first command result appears under "B > Fix""#
    ));
    assert!(refused(r#"one command result appears under "A > Fix""#));
    assert!(refused(r#"a result appears under "C > Fix""#));
}
