// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland-safe helpers for `features/sketch/centerline`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_model::sketch::{Sketch2D, SketchConstraintId, SketchEntityId};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
    ViewportPhysicalKey,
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

pub(super) fn line_midpoint_y(geometry: &Sketch2D, id: SketchEntityId) -> f64 {
    let line = geometry.line(id).unwrap();
    let a = geometry.point(line.endpoints[0]).unwrap().position[1];
    let b = geometry.point(line.endpoints[1]).unwrap().position[1];
    a.midpoint(b)
}

pub(super) fn line_midpoint_x(geometry: &Sketch2D, id: SketchEntityId) -> f64 {
    let line = geometry.line(id).unwrap();
    let a = geometry.point(line.endpoints[0]).unwrap().position[0];
    let b = geometry.point(line.endpoints[1]).unwrap().position[0];
    a.midpoint(b)
}

pub(super) fn line_endpoints(geometry: &Sketch2D, id: SketchEntityId) -> [[f64; 2]; 2] {
    let line = geometry.line(id).unwrap();
    [
        geometry.point(line.endpoints[0]).unwrap().position,
        geometry.point(line.endpoints[1]).unwrap().position,
    ]
}

pub(super) fn is_horizontal_line(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    let [a, b] = line_endpoints(geometry, id);
    (a[1] - b[1]).abs() < 1e-4 && (a[0] - b[0]).abs() > 1e-4
}

pub(super) fn is_vertical_line(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    let [a, b] = line_endpoints(geometry, id);
    (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() > 1e-4
}

/// Highest non-construction horizontal line in the edited sketch.
pub(super) fn upper_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .lines()
        .iter()
        .filter(|line| {
            !geometry.is_explicit_construction(line.id).unwrap_or(false)
                && is_horizontal_line(&geometry, line.id)
        })
        .max_by(|a, b| {
            line_midpoint_y(&geometry, a.id).total_cmp(&line_midpoint_y(&geometry, b.id))
        })
        .expect("expected upper horizontal non-construction line")
        .id
}

/// Lowest non-construction horizontal line in the edited sketch.
pub(super) fn lower_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .lines()
        .iter()
        .filter(|line| {
            !geometry.is_explicit_construction(line.id).unwrap_or(false)
                && is_horizontal_line(&geometry, line.id)
        })
        .min_by(|a, b| {
            line_midpoint_y(&geometry, a.id).total_cmp(&line_midpoint_y(&geometry, b.id))
        })
        .expect("expected lower horizontal non-construction line")
        .id
}

/// Leftmost vertical non-construction line in the edited sketch.
pub(super) fn left_vertical_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .lines()
        .iter()
        .filter(|line| {
            !geometry.is_explicit_construction(line.id).unwrap_or(false)
                && is_vertical_line(&geometry, line.id)
        })
        .min_by(|a, b| {
            line_midpoint_x(&geometry, a.id).total_cmp(&line_midpoint_x(&geometry, b.id))
        })
        .expect("expected left vertical rectangle edge")
        .id
}

pub(super) fn line_pixel(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    fraction: f64,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let [a, b] = line_endpoints(&geometry, id);
    world.sketch_pixel_of([
        a[0] + (b[0] - a[0]) * fraction,
        a[1] + (b[1] - a[1]) * fraction,
    ])
}

pub(super) fn select_line(world: &mut ApplicationWorld, id: SketchEntityId, fraction: f64) {
    for frac in [fraction, 0.35, 0.65, 0.25, 0.75] {
        let at = line_pixel(world, id, frac);
        synthetic_click(world, at);
        if selected_picks(world) == vec![SketchPickTarget::Entity(id)] {
            return;
        }
    }
    expect_only_entity_selected(world, id);
}

pub(super) fn open_line_context_menu(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    fraction: f64,
) {
    for frac in [fraction, 0.35, 0.65, 0.25, 0.75] {
        let at = line_pixel(world, id, frac);
        synthetic_right_click(world, at);
        if world.state().sketch_context.is_some() {
            return;
        }
    }
    assert!(
        world.state().sketch_context.is_some(),
        "expected sketch context menu to open on line {id:?}"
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

pub(super) fn click_ribbon_centerline(world: &mut ApplicationWorld) {
    let opened_format = !world.frame.runs.iter().any(|run| run.text == "Centerline");
    if opened_format {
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
        .find(|run| run.text == "Centerline")
        .unwrap_or_else(|| panic!("expected ribbon Centerline button in {:?}", world.text()));
    let at = diagnostics::pointer_pixels(run.center());
    synthetic_click(world, at);
    if opened_format
        && world.frame.runs.iter().any(|run| run.text == "Centerline")
        && let Some(format) = world.frame.runs.iter().find(|run| run.text == "Format")
    {
        let at = diagnostics::pointer_pixels(format.center());
        synthetic_click(world, at);
    }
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

pub(super) fn expect_only_entity_selected(world: &mut ApplicationWorld, entity: SketchEntityId) {
    assert_eq!(
        selected_picks(world),
        vec![SketchPickTarget::Entity(entity)],
        "expected entity {entity:?} to be the only selected object"
    );
}

pub(super) fn expect_line_centerline(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    expected: bool,
) {
    let geometry = world.edited_geometry();
    assert_eq!(
        geometry.is_centerline(id).unwrap(),
        expected,
        "line {id:?} centerline flag"
    );
    let scene_ok = world
        .app()
        .window
        .native
        .sketch_scene_status()
        .is_some_and(|scene| {
            scene.sketches.iter().any(|sketch| {
                sketch
                    .geometry
                    .is_centerline(id)
                    .is_ok_and(|flag| flag == expected)
            })
        });
    assert!(
        scene_ok,
        "expected viewport sketch scene line {id:?} centerline={expected}"
    );
}

pub(super) fn start_general_dimension(world: &mut ApplicationWorld) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    assert!(
        world.state().dimension_tool_active,
        "expected General Dimension to be active"
    );
}

pub(super) fn exit_general_dimension(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        if !world.state().dimension_tool_active
            && diagnostics::window_geometry("Edit Dimension").is_none()
        {
            break;
        }
        world.escape();
        world.pump(Vec::new());
    }
    assert!(
        !world.state().dimension_tool_active,
        "expected General Dimension to exit"
    );
}

pub(super) fn first_dimension_id(world: &mut ApplicationWorld) -> SketchConstraintId {
    world
        .edited_geometry()
        .dimensional_constraints()
        .next()
        .expect("expected a dimensional constraint")
        .0
        .id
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
    world.sketch_pixel_of([
        center[0] + circle.radius * angle.cos(),
        center[1] + circle.radius * angle.sin(),
    ])
}
