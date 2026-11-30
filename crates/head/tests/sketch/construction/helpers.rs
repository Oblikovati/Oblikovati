// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland-safe helpers for `features/sketch/construction`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_model::sketch::{SketchConstraintId, SketchEntityId};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
};

pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn synthetic_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn hover_pixel(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
}

pub(super) fn fit_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_sketch_fixture(world: &mut ApplicationWorld, relative: &str, writable: bool) {
    let source = scenario_root().join(relative);
    let path = if writable {
        let name = source.file_name().expect("fixture filename");
        let copy = world.scratch_folder().join(name);
        std::fs::copy(&source, &copy)
            .unwrap_or_else(|err| panic!("copy fixture {source:?} to {copy:?}: {err}"));
        world.saved_path = Some(copy.clone());
        copy
    } else {
        source
    };
    world.open_fixture(&path);
    world.previous_document = Some(world.active_id());
    edit_sketch1(world);
    world.expect_ready();
}

pub(super) fn edit_sketch1(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        let sketch = diagnostics::pointer_pixels(world.run("Sketch1").center());
        hover_pixel(world, sketch);
        synthetic_right_click(world, sketch);
        if world.text().contains("EditSketch") {
            click_popup_label(world, "Edit Sketch");
            world.pump(Vec::new());
        }
        if world.app().owner.active_sketch_edit().is_some() {
            break;
        }
    }
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected Sketch1 to be active for editing"
    );
    fit_view(world);
}

pub(super) fn first_circle_id(world: &mut ApplicationWorld) -> SketchEntityId {
    world
        .edited_geometry()
        .circles()
        .first()
        .expect("expected a circle in sketch")
        .id
}

pub(super) fn circle_circumference_pixel(world: &mut ApplicationWorld, angle: f64) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().first().copied().expect("circle");
    let center = geometry.point(circle.center).unwrap().position;
    let point = [
        center[0] + circle.radius * angle.cos(),
        center[1] + circle.radius * angle.sin(),
    ];
    world.sketch_pixel_of(point)
}

pub(super) fn circle_interior_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().first().copied().expect("circle");
    let center = geometry.point(circle.center).unwrap().position;
    world.sketch_pixel_of(center)
}

pub(super) fn clear_selection(world: &mut ApplicationWorld) {
    let bounds = world.viewport_bounds();
    let empty = [
        (bounds[0] + bounds[2]).saturating_sub(40) as i32,
        (bounds[1] + 40) as i32,
    ];
    for _ in 0..3 {
        synthetic_click(world, empty);
        if selected_picks(world).is_empty() {
            break;
        }
    }
    assert!(
        selected_picks(world).is_empty(),
        "expected cleared sketch selection"
    );
}

pub(super) fn selected_picks(world: &mut ApplicationWorld) -> Vec<SketchPickTarget> {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .selected_sketch_picks(edit.sketch)
        .into_iter()
        .map(|pick| pick.target())
        .collect()
}

pub(super) fn open_circle_context_menu(world: &mut ApplicationWorld) {
    // Pick bottom of circle (-pi/2) away from the Fix glyph at +pi/4.
    let at = circle_circumference_pixel(world, -std::f64::consts::FRAC_PI_2);
    synthetic_right_click(world, at);
    assert!(
        world.state().sketch_context.is_some(),
        "expected sketch context menu to open on circle"
    );
}

pub(super) fn click_popup_label(world: &mut ApplicationWorld, label: &str) {
    let needle = label.replace(' ', "");
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == needle)
        .or_else(|| {
            world
                .frame
                .runs
                .iter()
                .rev()
                .find(|run| run.text.contains(&needle))
        })
        .unwrap_or_else(|| panic!("expected popup label {label:?} in {:?}", world.text()));
    let at = diagnostics::pointer_pixels(run.center());
    synthetic_click(world, at);
}

pub(super) fn expect_circle_construction(world: &mut ApplicationWorld, expected: bool) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().first().copied().expect("circle");
    assert_eq!(
        geometry.is_construction(circle.id).unwrap(),
        expected,
        "circle construction flag"
    );
    let context_ok = world
        .app()
        .window
        .native
        .sketch_scene_status()
        .is_some_and(|scene| {
            scene.sketches.iter().any(|sketch| {
                sketch
                    .geometry
                    .is_construction(circle.id)
                    .is_ok_and(|flag| flag == expected)
            })
        });
    assert!(
        context_ok,
        "expected viewport sketch scene circle construction={expected}"
    );
}

pub(super) fn click_ribbon_construction(world: &mut ApplicationWorld) {
    if !world
        .frame
        .runs
        .iter()
        .any(|run| run.text == "Construction")
    {
        let format = world
            .frame
            .runs
            .iter()
            .find(|run| run.text == "Format")
            .unwrap_or_else(|| panic!("expected ribbon Format panel in {:?}", world.text()));
        let at = diagnostics::pointer_pixels(format.center());
        synthetic_click(world, at);
    }
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "Construction")
        .unwrap_or_else(|| panic!("expected ribbon Construction button in {:?}", world.text()));
    let at = diagnostics::pointer_pixels(run.center());
    synthetic_click(world, at);
}

pub(super) fn click_glyph(world: &mut ApplicationWorld, text: &str, right: bool) {
    let center = glyph_pixel(world, text);
    hover_pixel(world, center);
    if right {
        synthetic_right_click(world, center);
    } else {
        synthetic_click(world, center);
    }
}

pub(super) fn glyph_pixel(world: &mut ApplicationWorld, text: &str) -> [i32; 2] {
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == text)
        .unwrap_or_else(|| panic!("expected constraint glyph {text:?} in {:?}", world.text()));
    diagnostics::pointer_pixels(run.center())
}

pub(super) fn expect_only_entity_selected(world: &mut ApplicationWorld, entity: SketchEntityId) {
    assert_eq!(
        selected_picks(world),
        vec![SketchPickTarget::Entity(entity)],
        "expected entity {entity:?} to be the only selected object"
    );
}

pub(super) fn expect_only_constraint_selected(
    world: &mut ApplicationWorld,
    constraint: SketchConstraintId,
) {
    assert_eq!(
        selected_picks(world),
        vec![SketchPickTarget::GeometricConstraint(constraint)],
        "expected constraint {constraint:?} to be the only selected object"
    );
}

pub(super) fn expect_only_dimension_selected(
    world: &mut ApplicationWorld,
    dimension: SketchConstraintId,
) {
    assert_eq!(
        selected_picks(world),
        vec![SketchPickTarget::Dimension(dimension)],
        "expected dimension {dimension:?} to be the only selected object"
    );
}
