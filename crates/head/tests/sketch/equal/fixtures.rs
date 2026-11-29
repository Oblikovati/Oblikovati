// SPDX-License-Identifier: GPL-2.0-only
//! Shared Equal helpers plus rectangle (equal-01) and fixed-line rejection (equal-08) scenarios.
use super::horizontal_fixtures::{
    last_geometry, line_fraction_pixel, open_fixture_with_sketch, set_last_geometry,
    synthetic_click,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};

pub(super) fn invoke_equal(world: &mut ApplicationWorld) {
    invoke_constraint(world, "Equal", GuiSketchConstraint::Equal);
}

pub(super) fn invoke_fix(world: &mut ApplicationWorld) {
    invoke_constraint(world, "Fix", GuiSketchConstraint::Fix);
}

fn invoke_constraint(world: &mut ApplicationWorld, label: &str, expected: GuiSketchConstraint) {
    for _ in 0..2 {
        world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
        let ribbon_has = world.window_text("##application-ribbon").contains(label);
        let pos = if ribbon_has {
            diagnostics::pointer_pixels(world.run_in_window("##application-ribbon", label).center())
        } else {
            let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
            synthetic_click(world, point);
            diagnostics::pointer_pixels(
                world
                    .run_in_window("##ribbon-temporary-panel", label)
                    .center(),
            )
        };
        world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
        synthetic_click(world, pos);
        if world.state().active_sketch_constraint == Some(expected) {
            return;
        }
    }
    assert_eq!(world.state().active_sketch_constraint, Some(expected));
}

pub(super) fn line_length(geometry: &Sketch2D, id: SketchEntityId) -> f64 {
    let line = geometry.line(id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    (b[0] - a[0]).hypot(b[1] - a[1])
}

pub(super) fn arc_radius(geometry: &Sketch2D, id: SketchEntityId) -> f64 {
    let arc = geometry.arc(id).expect("expected sketch arc");
    let c = geometry.point(arc.center).unwrap().position;
    let s = geometry.point(arc.start).unwrap().position;
    (s[0] - c[0]).hypot(s[1] - c[1])
}

pub(super) fn equal_glyphs(world: &mut ApplicationWorld) -> Vec<crate::HeadConstraintMark> {
    world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.text == "=")
        .collect()
}

pub(super) fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn expect_equal_first_prompt(world: &mut ApplicationWorld) {
    let status = world.window_text("##status-bar");
    assert!(
        compact(&status).contains("Equal:Selectfirstline,circleorarc"),
        "expected Equal first-selection prompt, got {status:?}"
    );
}

pub(super) fn expect_equal_second_prompt(world: &mut ApplicationWorld) {
    let status = world.window_text("##status-bar");
    assert!(
        compact(&status).contains("Equal:Selectsecondline,circleorarc"),
        "expected Equal second-selection prompt, got {status:?}"
    );
}

fn rectangle_top_and_left(geometry: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let mut top = None;
    let mut left = None;
    for line in geometry.lines() {
        let a = geometry.point(line.endpoints[0]).unwrap().position;
        let b = geometry.point(line.endpoints[1]).unwrap().position;
        let horizontal = (a[1] - b[1]).abs() < 1e-4;
        if horizontal {
            let y = a[1].midpoint(b[1]);
            if top.is_none_or(|(_, best_y)| y > best_y) {
                top = Some((line.id, y));
            }
        } else {
            let x = a[0].midpoint(b[0]);
            if left.is_none_or(|(_, best_x)| x < best_x) {
                left = Some((line.id, x));
            }
        }
    }
    (
        top.expect("expected top rectangle edge").0,
        left.expect("expected left rectangle edge").0,
    )
}

// equal-01
#[given("a copy of `fixtures/cad/equal/rectangle-unequal.opd` is open with Sketch1 being edited")]
fn open_rectangle_unequal(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/equal/rectangle-unequal.opd");
}

#[given("a rectangle with unequal adjacent edges")]
fn verify_unequal_rectangle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4);
    let (top, left) = rectangle_top_and_left(&geometry);
    assert!(
        (line_length(&geometry, top) - line_length(&geometry, left)).abs() > 0.1,
        "expected unequal adjacent rectangle edges"
    );
}

#[when("the user invoke Equal and select its top and left edges")]
fn equal_top_and_left_edges(world: &mut ApplicationWorld) {
    invoke_equal(world);
    let (top, left) = rectangle_top_and_left(&world.edited_geometry());
    let top_px = line_fraction_pixel(world, top, 0.5);
    let left_px = line_fraction_pixel(world, left, 0.5);
    synthetic_click(world, top_px);
    synthetic_click(world, left_px);
}

#[then("the rectangle appears square-shaped and Equal glyphs appear")]
fn rectangle_is_square_with_equal_glyphs(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (top, left) = rectangle_top_and_left(&geometry);
    let diff = (line_length(&geometry, top) - line_length(&geometry, left)).abs();
    assert!(diff < 1e-4, "expected square rectangle, length diff {diff}");
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::Lines {
            relation: LineRelation::EqualLength,
            ..
        }
    )));
    assert_eq!(
        equal_glyphs(world).len(),
        2,
        "expected paired Equal glyphs on the rectangle edges"
    );
}

// equal-08
#[given("the user applies Fix separately to each independent oblique line")]
fn fix_both_oblique_lines(world: &mut ApplicationWorld) {
    invoke_fix(world);
    let lines: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    assert_eq!(lines.len(), 2);
    for id in lines {
        let px = line_fraction_pixel(world, id, 0.45);
        synthetic_click(world, px);
    }
    world.escape();
    world.pump(Vec::new());
}

#[given("both lines retain Fix relations")]
fn verify_both_lines_fixed(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let fixed_points: std::collections::BTreeSet<SketchEntityId> = geometry
        .constraints()
        .iter()
        .filter_map(|c| match c.relation {
            PlanarConstraint::Fix { point, .. } => Some(point),
            _ => None,
        })
        .collect();
    for line in geometry.lines() {
        assert!(
            line.endpoints.iter().all(|pt| fixed_points.contains(pt)),
            "expected all endpoints of {:?} to be fixed",
            line.id
        );
    }
    set_last_geometry(geometry);
}

#[when("the user invoke Equal and select upper then lower line interiors")]
fn equal_select_upper_then_lower(world: &mut ApplicationWorld) {
    invoke_equal(world);
    let geometry = world.edited_geometry();
    let mut lines: Vec<(SketchEntityId, f64)> = geometry
        .lines()
        .iter()
        .map(|l| {
            let a = geometry.point(l.endpoints[0]).unwrap().position;
            let b = geometry.point(l.endpoints[1]).unwrap().position;
            (l.id, a[1].midpoint(b[1]))
        })
        .collect();
    lines.sort_by(|x, y| y.1.total_cmp(&x.1));
    let upper = line_fraction_pixel(world, lines[0].0, 0.5);
    let lower = line_fraction_pixel(world, lines[1].0, 0.5);
    synthetic_click(world, upper);
    synthetic_click(world, lower);
}

#[then("both selected lines are highlighted blue")]
fn both_selected_lines_highlighted(world: &mut ApplicationWorld) {
    let selected: Vec<SketchEntityId> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|&(_, id)| id)
        .collect();
    let lines: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    assert!(
        lines.iter().all(|id| selected.contains(id)),
        "expected both lines {lines:?} highlighted, got {selected:?}"
    );
}

#[then("Equal requests its first line, circle or arc again")]
fn equal_requests_first_again(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(GuiSketchConstraint::Equal)
    );
    expect_equal_first_prompt(world);
}

#[then("Ready returns and the fixed geometry remains unmoved")]
fn ready_and_fixed_geometry_unmoved(world: &mut ApplicationWorld) {
    world.expect_ready();
    let before = last_geometry();
    let after = world.edited_geometry();
    for line in before.lines() {
        for &pt in &line.endpoints {
            let p0 = before.point(pt).unwrap().position;
            let p1 = after.point(pt).unwrap().position;
            assert!(
                (p0[0] - p1[0]).hypot(p0[1] - p1[1]) < 1e-6,
                "expected fixed line endpoint {pt:?} to remain unmoved"
            );
        }
    }
}
