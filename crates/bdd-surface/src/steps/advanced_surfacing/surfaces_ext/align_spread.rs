// SPDX-License-Identifier: GPL-2.0-only
//! Blending, Partial, and the dragged tangent of Align Surface (#4405).

use super::align_both::preview_tangent_alignment;
use crate::{
    a11y::A11yNode,
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            audit::{
                drawn_panels::pixel_of,
                notes::{recall, remember},
            },
            geometry_probe::Point3,
            shared::click_ui_widget,
            tool_picks::{accept, made},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
        shell::live_controls::{eventually, nodes},
    },
    world::BddWorld,
};
use cucumber::{given, then};

const TOGGLES: [&str; 4] = [
    "Lock Position",
    "Blending",
    "Partial",
    "Different End Scales",
];
const KEPT: [(&str, &str); 3] = [
    ("Extra CV Rows", "2"),
    ("Partial Start", "0.25"),
    ("Partial End", "0.75"),
];
const SCALE: &str = "Start Scale";
const NOTE: &str = "dragged-tangent";
/// The start of the aligned part of the edge (cm): the edge goes along Y from 0 to 10 cm.
const START: Point3 = [10.0, 2.5, 0.0];
/// The text of an arrow is this far to the right of its end and below it.
const LABEL_GAP: i16 = 8;
/// The pointer has whole pixels, and the arrow is some tens of pixels long.
const SCALE_ERROR: f64 = 0.1; // tol:display

fn tick(world: &mut BddWorld, toggle: &str) {
    reveal(world, toggle);
    click_ui_widget(world, toggle);
    expect::widget_checked(world, &[toggle], true);
}

/// The end of the arrow in pixels whose text is nearest to the start of the aligned part.
fn arrow_end(world: &BddWorld, words: &str) -> [i16; 2] {
    let base = pixel_of(world, START).map(f64::from);
    let end = |node: &A11yNode| {
        let [x, y, ..] = node.bounds.filter(|_| node.name == words)?;
        Some([x - LABEL_GAP, y - LABEL_GAP])
    };
    let far = |at: &[i16; 2]| {
        let apart = [0, 1].map(|axis| f64::from(at[axis]) - base[axis]);
        apart[0].hypot(apart[1])
    };
    eventually("the arrow of a tangent", || {
        let all = nodes(world);
        let nearest = all.iter().filter_map(end);
        let nearest = nearest.min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.ok_or_else(|| format!("expected an arrow with {words:?}, got none"))
    })
}

/// Pull the end of the arrow to `scale` times its present length.
fn drag_tangent(world: &mut BddWorld, scale: i16) {
    let end = arrow_end(world, "Tangent 1");
    let base = pixel_of(world, START);
    let goal = [0, 1].map(|axis| base[axis] + scale * (end[axis] - base[axis]));
    let dragged = world.drag_between(end, goal, 8);
    dragged.unwrap_or_else(|e| panic!("drag the tangent from {end:?} to {goal:?}: {e}"));
}

#[given(
    "an accepted alignment at Continuity G1 with Lock Position Row on, Blending on with 2 rows, Partial from 0.25 to 0.75 and a tangent-length manipulator dragged to 2.0 at the start of the edge"
)]
fn given_spread_alignment(world: &mut BddWorld) {
    preview_tangent_alignment(world);
    for toggle in &TOGGLES[..3] {
        tick(world, toggle);
    }
    for (field, value) in KEPT {
        reveal(world, field);
        fill_field(world, field, value);
    }
    drag_tangent(world, 2);
    reveal(world, SCALE);
    let scale = expect::number_in_field(world, SCALE);
    assert!((scale - 2.0).abs() < SCALE_ERROR, "{SCALE} is {scale}");
    remember(world, NOTE, &[scale]);
    accept(world);
    let aligned = made(world);
    assert_feature_healthy(world, &aligned);
}

#[then(
    "Lock Position Row, the Blending row count, the Partial range and the tangent-length value show the values I set"
)]
fn then_spread_is_kept(world: &mut BddWorld) {
    for toggle in TOGGLES {
        reveal(world, toggle);
        expect::widget_checked(world, &[toggle], true);
    }
    for (field, value) in KEPT {
        reveal(world, field);
        expect::field_value(world, field, value);
    }
    reveal(world, SCALE);
    let scale = expect::number_in_field(world, SCALE);
    assert_eq!(vec![scale], recall(world, NOTE), "{SCALE}");
}
