// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use super::{rectangle_input::placement_owner, slot_input::deliver};
use crate::{SketchPlacementTool, placement_test_inputs::*};
use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

fn field_key(key: ViewportPhysicalKey) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        command: None,
        pressed: true,
        modifiers: Default::default(),
    })
}
fn enter_expression(owner: &mut TestOwner, expression: &str, key: ViewportPhysicalKey) {
    let mut events: Vec<ViewportEvent> = expression
        .chars()
        .map(|character| ViewportEvent::Input(ViewportInput::Text(character)))
        .collect();
    events.push(field_key(key));
    deliver(owner, &events);
}
fn parameter_rectangle_owner() -> (TestOwner, u64, DocumentSketchId) {
    let (mut owner, document, sketch) = placement_owner(SketchPlacementTool::Rectangle);
    add_size_parameter(&mut owner);
    owner
        .start_sketch_placement(document, sketch, SketchPlacementTool::Rectangle)
        .unwrap();
    (owner, document, sketch)
}
fn add_size_parameter(owner: &mut TestOwner) {
    Client::new(owner.document_host())
        .parameters()
        .add(&ParameterSetArgs {
            name: "size".into(),
            expression: "10 mm".into(),
            ..Default::default()
        })
        .unwrap();
}
fn origin_rectangle_owner() -> (TestOwner, u64, DocumentSketchId) {
    let (mut owner, _awake) = owner();
    owner.create_part_document().unwrap();
    owner.edit_sketch_from_gui(true).unwrap();
    add_size_parameter(&mut owner);
    let edit = owner.active_sketch_edit().unwrap();
    Client::new(owner.document_host())
        .sketch()
        .set_inference_scope(&oblikovati_api::wire::SketchInferenceScopeView {
            sketch_index: 0,
            scope: oblikovati_api::types::INFERENCE_SCOPE_ALL_GEOMETRY,
            entities: None,
        })
        .unwrap();
    owner
        .start_sketch_placement(edit.document, edit.sketch, SketchPlacementTool::Rectangle)
        .unwrap();
    (owner, edit.document, edit.sketch)
}
#[test]
fn origin_coincidence_and_two_size_fields_remove_all_rectangle_freedom() {
    let (mut owner, document, sketch) = origin_rectangle_owner();
    begin_rectangle_preview(&mut owner);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Tab);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Enter);
    verify_dimensions(&owner, document, sketch);
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .analyze_sketch(sketch)
            .unwrap()
            .degrees_of_freedom,
        0
    );
    let geometry = rectangle_geometry(&owner, document, sketch);
    assert_eq!(
        geometry
            .constraints()
            .iter()
            .filter(|constraint| matches!(
                constraint.relation,
                oblikovati_model::sketch::PlanarConstraint::Coincident { .. }
            ))
            .count(),
        1
    );
}
#[test]
fn parameter_edits_and_history_keep_the_origin_rectangle_fully_constrained() {
    let (mut owner, document, sketch) = origin_rectangle_owner();
    begin_rectangle_preview(&mut owner);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Tab);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Enter);
    assert_origin_size(&owner, document, sketch, 1.);
    set_origin_size(&mut owner, "20 mm");
    assert_origin_size(&owner, document, sketch, 2.);
    deliver(
        &mut owner,
        &[key(oblikovati_viewport::ViewportKey::Undo, true)],
    );
    assert_origin_size(&owner, document, sketch, 1.);
    deliver(
        &mut owner,
        &[key(oblikovati_viewport::ViewportKey::Redo, true)],
    );
    assert_origin_size(&owner, document, sketch, 2.);
}
fn set_origin_size(owner: &mut TestOwner, expression: &str) {
    Client::new(owner.document_host())
        .parameters()
        .set(&ParameterSetArgs {
            name: "size".into(),
            expression: expression.into(),
            ..Default::default()
        })
        .unwrap();
}
fn assert_origin_size(owner: &TestOwner, document: u64, sketch: DocumentSketchId, expected: f64) {
    let session = owner.documents().workspace().session(document).unwrap();
    assert_eq!(
        session.analyze_sketch(sketch).unwrap().degrees_of_freedom,
        0
    );
    let geometry = session.snapshot().sketches.get(sketch).unwrap().geometry();
    assert_eq!(geometry.dimensional_constraints().count(), 2);
    for (constraint, parameter) in geometry.dimensional_constraints() {
        assert_eq!(
            session.snapshot().parameters.get(parameter).unwrap().source,
            "size"
        );
        assert!(!geometry.dimension_is_reference(constraint.id).unwrap());
        assert!((geometry.measure_dimension(constraint.id).unwrap().value - expected).abs() < 1e-9);
    }
}
#[test]
fn typed_rectangle_fields_commit_parameter_dimensions_in_one_history_step() {
    let (mut owner, document, sketch) = parameter_rectangle_owner();
    let before = owner.gui_command_state().unwrap();
    begin_rectangle_preview(&mut owner);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Tab);
    assert_eq!(
        super::sketch_tools::without_tool_state(owner.gui_command_state().unwrap()),
        super::sketch_tools::without_tool_state(before.clone())
    );
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Enter);
    verify_dimensions(&owner, document, sketch);
    deliver(
        &mut owner,
        &[key(oblikovati_viewport::ViewportKey::Undo, true)],
    );
    assert!(
        rectangle_geometry(&owner, document, sketch)
            .lines()
            .is_empty()
    );
}
fn begin_rectangle_preview(owner: &mut TestOwner) {
    deliver(
        owner,
        &[button([0, 0], true), button([0, 0], false), motion([4, 3])],
    );
}
fn rectangle_geometry(
    owner: &TestOwner,
    document: u64,
    sketch: DocumentSketchId,
) -> &oblikovati_model::sketch::Sketch2D {
    owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .snapshot()
        .sketches
        .get(sketch)
        .unwrap()
        .geometry()
}
#[test]
fn invalid_field_keeps_preview_and_history_until_corrected() {
    let (mut owner, document, sketch) = parameter_rectangle_owner();
    begin_rectangle_preview(&mut owner);
    let before = owner.gui_command_state().unwrap();
    // A value that does not evaluate holds its field: neither Tab nor Enter takes it anywhere.
    enter_expression(&mut owner, "missing_size", ViewportPhysicalKey::Tab);
    deliver(&mut owner, &[field_key(ViewportPhysicalKey::Enter)]);
    assert_eq!(
        super::sketch_tools::without_tool_state(owner.gui_command_state().unwrap()),
        super::sketch_tools::without_tool_state(before.clone())
    );
    assert!(
        rectangle_geometry(&owner, document, sketch)
            .lines()
            .is_empty()
    );
    assert!(owner.placement_preview().is_some());
    deliver(&mut owner, &[field_key(ViewportPhysicalKey::Escape)]);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Tab);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Enter);
    verify_dimensions(&owner, document, sketch);
}
#[test]
fn zero_rectangle_sizes_keep_prompt_and_allow_a_later_valid_rectangle() {
    for (width, height) in [("0", "4"), ("4", "0")] {
        let (mut owner, document, sketch) = parameter_rectangle_owner();
        begin_rectangle_preview(&mut owner);
        enter_expression(&mut owner, width, ViewportPhysicalKey::Tab);
        enter_expression(&mut owner, height, ViewportPhysicalKey::Tab);
        assert!(matches!(
            owner.take_command_notice(),
            Some(DesktopCommandNotice::PlacementPrompt { .. })
        ));
        assert!(owner.sketch_preview().is_none());
        enter_expression(&mut owner, "", ViewportPhysicalKey::Enter);
        assert!(
            rectangle_geometry(&owner, document, sketch)
                .lines()
                .is_empty()
        );
        begin_rectangle_preview(&mut owner);
        enter_expression(&mut owner, "4", ViewportPhysicalKey::Tab);
        enter_expression(&mut owner, "5", ViewportPhysicalKey::Enter);
        assert_eq!(
            rectangle_geometry(&owner, document, sketch).lines().len(),
            4
        );
    }
}
#[test]
fn solved_preview_has_commit_geometry_and_does_not_reserve_live_identities() {
    let (mut owner, document, sketch) = parameter_rectangle_owner();
    begin_rectangle_preview(&mut owner);
    let before = owner.gui_command_state().unwrap();
    let mark = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .high_water();
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Tab);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Tab);
    let Some(oblikovati_model::sketch_presentation::ViewportSketchPreview::Resolved {
        geometry,
        members,
        ..
    }) = owner.sketch_preview()
    else {
        panic!("locked rectangle: expected solved private preview");
    };
    assert_eq!(members.len(), 4);
    assert_eq!(
        super::sketch_tools::without_tool_state(owner.gui_command_state().unwrap()),
        super::sketch_tools::without_tool_state(before.clone())
    );
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .high_water(),
        mark
    );
    assert!(
        rectangle_geometry(&owner, document, sketch)
            .lines()
            .is_empty()
    );
    enter_expression(&mut owner, "", ViewportPhysicalKey::Enter);
    assert_eq!(
        rectangle_geometry(&owner, document, sketch).recipe(),
        geometry.recipe()
    );
}
#[test]
fn field_status_names_active_field_and_restart_does_not_reuse_locks() {
    let (mut owner, document, sketch) = parameter_rectangle_owner();
    begin_rectangle_preview(&mut owner);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Tab);
    assert!(
        matches!(owner.take_command_notice(), Some(DesktopCommandNotice::PlacementPrompt { message }) if message.contains("Width: size") && message.contains("[Height:"))
    );
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Enter);
    begin_rectangle_preview(&mut owner);
    deliver(&mut owner, &[button([4, 3], true)]);
    let geometry = rectangle_geometry(&owner, document, sketch);
    assert_eq!(geometry.lines().len(), 8);
    assert_eq!(geometry.dimensional_constraints().count(), 2);
}
#[test]
fn escape_clears_started_entry_before_canceling_the_placement_tool() {
    let (mut owner, document, sketch) = parameter_rectangle_owner();
    begin_rectangle_preview(&mut owner);
    enter_expression(&mut owner, "size", ViewportPhysicalKey::Escape);
    let cancel = key(oblikovati_viewport::ViewportKey::Cancel, true);
    assert!(owner.placement_active());
    deliver(
        &mut owner,
        &[ViewportEvent::Input(ViewportInput::Text('9')), cancel],
    );
    assert!(owner.placement_active());
    deliver(&mut owner, &[cancel]);
    assert!(!owner.placement_active());
    assert!(
        rectangle_geometry(&owner, document, sketch)
            .lines()
            .is_empty()
    );
}
fn verify_dimensions(owner: &TestOwner, document: u64, sketch: DocumentSketchId) {
    let snapshot = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .snapshot();
    let geometry = snapshot.sketches.get(sketch).unwrap().geometry();
    assert_eq!(geometry.lines().len(), 4);
    assert_eq!(geometry.dimensional_constraints().count(), 2);
    for (constraint, parameter) in geometry.dimensional_constraints() {
        assert_eq!(snapshot.parameters.get(parameter).unwrap().source, "size");
        assert!((geometry.measure_dimension(constraint.id).unwrap().value - 1.).abs() < 1e-9);
    }
}
