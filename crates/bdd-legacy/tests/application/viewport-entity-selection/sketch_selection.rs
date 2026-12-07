// SPDX-License-Identifier: GPL-2.0-only
//! Active 2D sketch Ctrl+A select-all and window-box selection steps.
use super::super::ApplicationWorld;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEntityId, SketchPointInput, SketchPrimitiveCreation};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
    ViewportPhysicalKey,
};

fn add_primitive(
    world: &mut ApplicationWorld,
    primitive: &SketchPrimitiveCreation,
) -> SketchEntityId {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected active sketch edit");
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(edit.sketch, primitive)
        .expect("create sketch primitive")
        .entity
}

fn fit_sketch_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.75 })
        .expect("fit view");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("an active sketch with lines, arcs and circles")]
fn active_sketch_with_lines_arcs_circles(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    add_primitive(
        world,
        &SketchPrimitiveCreation::Line {
            endpoints: [
                SketchPointInput::New([-4.0, 2.0]),
                SketchPointInput::New([-1.0, 2.0]),
            ],
            construction: false,
            centerline: false,
        },
    );
    add_primitive(
        world,
        &SketchPrimitiveCreation::Line {
            endpoints: [
                SketchPointInput::New([-4.0, -2.0]),
                SketchPointInput::New([-1.0, -2.0]),
            ],
            construction: false,
            centerline: false,
        },
    );
    add_primitive(
        world,
        &SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New([0.0, 0.0]),
            endpoints: [
                SketchPointInput::New([1.0, 0.0]),
                SketchPointInput::New([0.0, 1.0]),
            ],
            counter_clockwise: true,
            construction: false,
        },
    );
    add_primitive(
        world,
        &SketchPrimitiveCreation::Circle {
            center: SketchPointInput::New([3.0, 0.0]),
            radius: 1.0,
            construction: false,
        },
    );
    fit_sketch_view(world);
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert_eq!(geometry.arcs().len(), 1);
    assert_eq!(geometry.circles().len(), 1);
}

#[when("the user presses Ctrl+A")]
fn press_ctrl_a(world: &mut ApplicationWorld) {
    let modifiers = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::A,
        layout_key: oblikovati_gui::GuiKey::A,
        pressed: true,
        modifiers,
        command: None,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::A,
        layout_key: oblikovati_gui::GuiKey::A,
        pressed: false,
        modifiers,
        command: None,
    })]);
    world.pump(Vec::new());
}

#[then("every sketch entity is selected and the status reports the count")]
fn every_sketch_entity_selected_with_status_count(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let mut expected: Vec<u64> = Vec::new();
    expected.extend(geometry.lines().iter().map(|line| line.id.0));
    expected.extend(geometry.arcs().iter().map(|arc| arc.id.0));
    expected.extend(geometry.circles().iter().map(|circle| circle.id.0));
    expected.sort_unstable();

    let mut actual: Vec<u64> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|&(_, entity)| entity.0)
        .collect();
    actual.sort_unstable();

    assert_eq!(actual, expected, "expected every sketch entity selected");
    let count = expected.len();
    world.expect_status(&format!("Sketch selection count: {count}."));
}

#[then("pressing Delete removes them all")]
fn pressing_delete_removes_all(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Delete, false);
    world.pump(Vec::new());
    let geometry = world.edited_geometry();
    assert!(geometry.lines().is_empty(), "expected all lines deleted");
    assert!(geometry.arcs().is_empty(), "expected all arcs deleted");
    assert!(
        geometry.circles().is_empty(),
        "expected all circles deleted"
    );
}

#[given("an active sketch with several entities")]
fn active_sketch_with_several_entities(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    // Fully inside the left window [-5..=-1, -2..=2]:
    add_primitive(
        world,
        &SketchPrimitiveCreation::Line {
            endpoints: [
                SketchPointInput::New([-4.0, -1.0]),
                SketchPointInput::New([-2.0, -1.0]),
            ],
            construction: false,
            centerline: false,
        },
    );
    add_primitive(
        world,
        &SketchPrimitiveCreation::Circle {
            center: SketchPointInput::New([-3.0, 1.0]),
            radius: 0.5,
            construction: false,
        },
    );
    // Partially crosses the window boundary (must NOT be selected):
    add_primitive(
        world,
        &SketchPrimitiveCreation::Line {
            endpoints: [
                SketchPointInput::New([-1.5, 0.0]),
                SketchPointInput::New([2.0, 0.0]),
            ],
            construction: false,
            centerline: false,
        },
    );
    // Completely outside the window (must NOT be selected):
    add_primitive(
        world,
        &SketchPrimitiveCreation::Line {
            endpoints: [
                SketchPointInput::New([2.5, -1.0]),
                SketchPointInput::New([4.5, 1.0]),
            ],
            construction: false,
            centerline: false,
        },
    );
    fit_sketch_view(world);
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 3);
    assert_eq!(geometry.circles().len(), 1);
}

#[when("the user drags a window around part of the sketch")]
fn drag_window_around_part_of_sketch(world: &mut ApplicationWorld) {
    let start = world.sketch_pixel_of([-5.0, -2.0]);
    let mid = world.sketch_pixel_of([-3.0, 0.0]);
    let end = world.sketch_pixel_of([-1.0, 2.0]);
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: start,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: start,
            modifiers,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: mid,
        modifiers,
    })]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: end,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: end,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

#[then("the entities fully inside the window are selected and the others are not")]
fn entities_fully_inside_window_selected(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let inside_line = geometry.lines()[0].id.0;
    let inside_circle = geometry.circles()[0].id.0;
    let crossing_line = geometry.lines()[1].id.0;
    let outside_line = geometry.lines()[2].id.0;

    let mut expected = vec![inside_line, inside_circle];
    expected.sort_unstable();
    let mut actual: Vec<u64> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|&(_, entity)| entity.0)
        .collect();
    actual.sort_unstable();

    assert_eq!(
        actual, expected,
        "expected only fully enclosed entities selected (not crossing={crossing_line} or outside={outside_line})"
    );
}
