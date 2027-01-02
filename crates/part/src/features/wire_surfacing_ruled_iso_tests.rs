// SPDX-License-Identifier: GPL-2.0-only
//! A flange can start on a curve inside a surface, `multi-surface-draft-21` (#4405).
use crate::features::{
    PartFeatureKind as Kind,
    panel_surface_primary_tests::assert_corner,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use crate::tolerances::COARSE_SOLVER_TOL;
use oblikovati_command_core::PanelValue;

/// The curve that a click at `place` selects, when the camera looks down.
fn curve_near(part: &mut Fixture, [x, y]: [f64; 2]) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let line = [[x, y, 5.0], [0.0, 0.0, -1.0]];
    let hit = evaluated.pick_surface(&part.doc, line, &[([0.0, 100.0], false)]);
    let curve = evaluated.iso_curve_near(&hit.unwrap().unwrap()).unwrap();
    curve.expect("a spline surface")
}

fn flange_on(items: &[&str]) -> [(&'static str, PanelValue); 4] {
    let items = items.iter().map(|item| (*item).to_owned()).collect();
    [
        ("edges", PanelValue::Selection(items)),
        ("type", chosen("Sweep")),
        ("direction", selected(["origin/axis/z"])),
        ("distance", typed("20 mm")),
    ]
}

#[test]
fn a_ruled_surface_starts_at_a_curve_inside_a_surface() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let curve = curve_near(&mut part, [1.9, 2.7]);
    part.panel(Kind::RuledSurface, &flange_on(&[&curve]));
    assert_corner(&part, [1.8, 6.0, 2.0]);
    assert_corner(&part, [1.8, 0.0, 0.0]);
    let edge = part.edge([3.0, 6.0, 0.0]);
    let both = flange_on(&[&curve, &edge]);
    part.assert_panel_refused(Kind::RuledSurface, &both, "or only edges");
}

/// The surface is 6 cm wide, thus the third of the ten steps is at 1.8 cm.
#[test]
fn a_click_selects_and_draws_the_nearest_step() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let curve = curve_near(&mut part, [1.9, 2.7]);
    let face = part.face([3.0, 3.0, 0.0], [0.0, 0.0, 1.0]);
    let key = face.trim_start_matches("face:");
    assert!(curve.ends_with(&format!(":0.3:{key}")), "{curve}");
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let lines = evaluated.item_outline(&part.doc, &curve).unwrap();
    let mut places = lines.iter().flatten();
    assert!(places.all(|at| (at[0] - 1.8).abs() < COARSE_SOLVER_TOL));
}
