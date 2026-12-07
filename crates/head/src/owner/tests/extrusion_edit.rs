// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn typed_extrude_accepts_taper_and_publishes_the_widened_body() {
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    let mut input = request();
    input.distance = "8 mm".into();
    input.taper = "5 deg".into();
    let reply = Client::new(owner.document_host())
        .features()
        .add_feature(&input)
        .unwrap()
        .0
        .unwrap();
    assert_eq!(reply["feature"], "Extrusion1");
    owner.take_scene().unwrap().unwrap();

    let workspace = owner.documents().workspace();
    let session = workspace.session(document).unwrap();
    let snapshot = session.snapshot();
    let id = oblikovati_model::feature::FeatureId(1);
    let feature = snapshot.work_geometry.get(id).unwrap();
    let oblikovati_model::feature::part::PartFeatureDefinition::SketchPrism(prism) =
        feature.definition()
    else {
        panic!("expected a saved extrusion");
    };
    let taper = prism
        .taper()
        .unwrap()
        .resolve(&snapshot.parameters)
        .unwrap();
    assert!((taper.to_degrees() - 5.).abs() < 1e-9);

    let guid = workspace.identity(document).unwrap().internal_name;
    let evaluated = owner.part_scenes.current(session).unwrap();
    let body = evaluated.body(id).unwrap();
    let key = body.body_reference_key(session.history(), guid).unwrap();
    let report = body
        .as_prism()
        .unwrap()
        .body_report(session.history(), guid, key)
        .unwrap();
    let depth = 0.8_f64;
    let slope = taper.tan();
    let volume = depth + 2. * depth.powi(2) * slope + 4. / 3. * depth.powi(3) * slope.powi(2);
    assert!((report.properties.volume - volume).abs() < 1e-8);
}

#[test]
fn typed_distance_edit_accepts_literal_extrusions_without_editing_sketch_parameters() {
    use oblikovati_api::wire::{EditFeatureArgs, FeatureRefArgs, ScalarEdit};
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    let mut input = request();
    input.distance = "10 mm".into();
    let response = Client::new(owner.document_host())
        .features()
        .add_feature(&input)
        .unwrap();
    let id = response.0.unwrap()["id"].as_u64().unwrap();
    let distance = {
        let session = owner.documents().workspace().session(document).unwrap();
        let snapshot = session.snapshot();
        let parameter = snapshot
            .parameters
            .find("d0")
            .expect("owned distance parameter");
        let detail = snapshot.parameters.get(parameter).unwrap();
        assert_eq!(detail.source, "10 mm");
        assert!(detail.built_in);
        let feature = snapshot
            .work_geometry
            .get(oblikovati_model::feature::FeatureId(id))
            .unwrap();
        assert_eq!(feature.owned_scalars()[0].role, "distance");
        assert_eq!(feature.owned_scalars()[0].parameter, parameter);
        parameter
    };
    let request = EditFeatureArgs {
        id,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "20 mm".into(),
        }]),
        ..Default::default()
    };
    Client::new(owner.document_host())
        .features()
        .edit(&request)
        .unwrap();
    let detail = Client::new(owner.document_host())
        .features()
        .get(&FeatureRefArgs { id })
        .unwrap();
    assert_eq!(detail.feature.scalars.unwrap()[0].value, 20.);
    let session = owner.documents().workspace().session(document).unwrap();
    let parameters = &session.snapshot().parameters;
    assert_eq!(parameters.find("d0"), Some(distance));
    assert_eq!(parameters.get(distance).unwrap().source, "20 mm");
    assert_eq!(
        parameters
            .model_value(parameters.find("width").unwrap())
            .unwrap()
            .value,
        1.
    );
    Client::new(owner.document_host())
        .features()
        .delete(&FeatureRefArgs { id })
        .unwrap();
    let snapshot = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .snapshot();
    assert!(snapshot.parameters.find("d0").is_none());
    Client::new(owner.document_host())
        .transactions()
        .undo()
        .unwrap();
    let snapshot = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .snapshot();
    assert_eq!(snapshot.parameters.find("d0"), Some(distance));
}

#[test]
fn distance_edit_preview_uses_private_candidate_and_cancel_preserves_history() {
    use oblikovati_api::wire::FeatureRefArgs;
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    let mut input = request();
    input.distance = "10 mm".into();
    let response = Client::new(owner.document_host())
        .features()
        .add_feature(&input)
        .unwrap();
    let id = response.0.unwrap()["id"].as_u64().unwrap();
    let original = owner.take_scene().unwrap().unwrap();
    owner
        .select_browser_feature(document, oblikovati_model::feature::FeatureId(id))
        .unwrap();
    assert!(!owner.current_browser_outline().is_empty());
    let generation = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation();
    assert!(
        owner
            .preview_edited_extrusion(document, id, "20 mm", None, None)
            .unwrap()
    );
    assert_eq!(
        owner.extrusion_preview.as_ref().unwrap().3,
        crate::owner::owner_extrusion_preview::PreviewKind::Replacement
    );
    assert!(owner.current_browser_outline().is_empty());
    let preview = owner.take_scene().unwrap().unwrap();
    assert_ne!(
        triangle_positions(&original.scene),
        triangle_positions(&preview.scene)
    );
    assert!(
        preview
            .scene
            .triangles
            .iter()
            .all(|triangle| triangle.color == [1., 0.65, 0.1, 1.])
    );
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .generation(),
        generation
    );
    let value = Client::new(owner.document_host())
        .features()
        .get(&FeatureRefArgs { id })
        .unwrap()
        .feature
        .scalars
        .unwrap()[0]
        .value;
    assert_eq!(value, 10.);
    assert!(owner.clear_extrusion_preview());
    assert!(!owner.current_browser_outline().is_empty());
    let restored = owner.take_scene().unwrap().unwrap();
    assert_eq!(
        triangle_positions(&original.scene),
        triangle_positions(&restored.scene)
    );
    assert!(
        owner
            .preview_edited_extrusion(document, id, "0 mm", None, None)
            .is_err()
    );
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .generation(),
        generation
    );
}

fn triangle_positions(scene: &oblikovati_viewport::ViewportScene) -> Vec<[[f32; 3]; 3]> {
    scene
        .triangles
        .iter()
        .map(|triangle| triangle.positions)
        .collect()
}

#[test]
fn stale_extrusion_edit_is_rejected_without_changing_the_feature() {
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    let mut input = request();
    input.distance = "10 mm".into();
    Client::new(owner.document_host())
        .features()
        .add_feature(&input)
        .unwrap();
    let generation = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation();
    let request = oblikovati_gui::GuiExtrudeEditRequest {
        generation: Some(generation + 1),
        document,
        feature: oblikovati_model::feature::FeatureId(1),
        distance: "20 mm".into(),
        second_distance: None,
        taper: None,
    };
    assert!(
        owner
            .commit_extrusion_edit(&request)
            .unwrap_err()
            .contains("generation")
    );
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .generation(),
        generation
    );
}

#[test]
fn owned_extrusion_taper_drives_model_states_validation_undo_redo_and_persistence() {
    use oblikovati_api::wire::{
        CreateModelStateArgs, ModelStateTableParameter, ModelStateTableParameterCell, RepRef,
        SetModelStateTableArgs,
    };
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    let mut input = request();
    input.distance = "10 mm".into();
    input.taper = "0 deg".into();
    Client::new(owner.document_host())
        .features()
        .add_feature(&input)
        .unwrap();

    // Verify owned d0 (distance) and d1 (taper, 0 deg) parameters.
    let (distance_id, taper_id) = {
        let session = owner.documents().workspace().session(document).unwrap();
        let snapshot = session.snapshot();
        let d0 = snapshot.parameters.find("d0").expect("owned d0");
        let d1 = snapshot.parameters.find("d1").expect("owned d1");
        assert_eq!(snapshot.parameters.get(d0).unwrap().source, "10 mm");
        assert_eq!(snapshot.parameters.get(d1).unwrap().source, "0 deg");
        let feature = snapshot
            .work_geometry
            .get(oblikovati_model::feature::FeatureId(1))
            .unwrap();
        let roles: Vec<_> = feature
            .owned_scalars()
            .iter()
            .map(|b| (b.role.as_str(), b.parameter))
            .collect();
        assert_eq!(roles, vec![("distance", d0), ("taper", d1)]);
        (d0, d1)
    };

    let depth = 1.0_f64;
    let vol_0_mm3 = 1000.0;
    let slope_5 = 5.0_f64.to_radians().tan();
    let vol_5_mm3 =
        (depth + 2.0 * depth.powi(2) * slope_5 + 4.0 / 3.0 * depth.powi(3) * slope_5.powi(2))
            * 1000.0;

    let mass0 = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((mass0.volume_mm3 - vol_0_mm3).abs() < 1e-4);

    // Create Copy State and inspect available model-state parameters.
    let copy_id = Client::new(owner.document_host())
        .model_states()
        .create(&CreateModelStateArgs {
            name: "Copy State".into(),
            ..Default::default()
        })
        .unwrap()
        .model_state
        .id;
    Client::new(owner.document_host())
        .model_states()
        .activate(&RepRef { id: copy_id })
        .unwrap();

    let table = Client::new(owner.document_host())
        .model_states()
        .get_table(&Default::default())
        .unwrap();
    let avail = table.available_parameters.as_ref().unwrap();
    let avail_d1 = avail
        .iter()
        .find(|p| p.id == taper_id)
        .expect("d1 in table");
    assert_eq!(avail_d1.name, "d1");
    assert_eq!(avail_d1.unit, "deg");
    assert_eq!(avail_d1.base_expression, "0 deg");
    assert_eq!(avail_d1.feature_id, 1);

    let rows = table.rows.as_ref().unwrap();
    let primary_row = rows.iter().find(|r| r.name == "Primary").unwrap();
    let copy_row = rows.iter().find(|r| r.name == "Copy State").unwrap();
    let make_edit = |copy_taper: &str| SetModelStateTableArgs {
        expected_generation: table.generation,
        rows: table.rows.clone(),
        columns: table.columns.clone(),
        properties: table.properties.clone(),
        suppressions: table.suppressions.clone(),
        parameters: Some(vec![
            ModelStateTableParameter {
                parameter_id: distance_id,
                base: "10 mm".into(),
                cells: Some(vec![
                    ModelStateTableParameterCell {
                        row: primary_row.ref_.clone(),
                        expression: None,
                    },
                    ModelStateTableParameterCell {
                        row: copy_row.ref_.clone(),
                        expression: None,
                    },
                ]),
            },
            ModelStateTableParameter {
                parameter_id: taper_id,
                base: "0 deg".into(),
                cells: Some(vec![
                    ModelStateTableParameterCell {
                        row: primary_row.ref_.clone(),
                        expression: None,
                    },
                    ModelStateTableParameterCell {
                        row: copy_row.ref_.clone(),
                        expression: Some(Box::new(copy_taper.into())),
                    },
                ]),
            },
        ]),
    };

    // Validation refuses invalid taper dimension and out-of-range angle.
    let bad_unit = Client::new(owner.document_host())
        .model_states()
        .verify_table(&make_edit("5 mm"))
        .unwrap();
    assert!(!bad_unit.valid, "dimension mismatch must fail verification");
    let bad_angle = Client::new(owner.document_host())
        .model_states()
        .verify_table(&make_edit("90 deg"))
        .unwrap();
    assert!(!bad_angle.valid, "90 deg taper must fail verification");

    // Apply valid 5 deg taper on Copy State; verify 5-deg and 0-deg solids.
    Client::new(owner.document_host())
        .model_states()
        .set_table(&make_edit("5 deg"))
        .unwrap();
    let mass_copy = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!(
        (mass_copy.volume_mm3 - vol_5_mm3).abs() < 1e-2,
        "expected 5-deg volume {vol_5_mm3:.4}, got {:.4}",
        mass_copy.volume_mm3
    );

    let primary_id = primary_row.ref_.member_id;
    Client::new(owner.document_host())
        .model_states()
        .activate(&RepRef { id: primary_id })
        .unwrap();
    let mass_primary = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((mass_primary.volume_mm3 - vol_0_mm3).abs() < 1e-4);

    // Undo/redo across model-state activation & table edit.
    Client::new(owner.document_host())
        .transactions()
        .undo()
        .unwrap();
    let mass_after_undo_activate = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((mass_after_undo_activate.volume_mm3 - vol_5_mm3).abs() < 1e-2);

    Client::new(owner.document_host())
        .transactions()
        .undo()
        .unwrap();
    let mass_after_undo_table = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((mass_after_undo_table.volume_mm3 - vol_0_mm3).abs() < 1e-4);

    Client::new(owner.document_host())
        .transactions()
        .redo()
        .unwrap();
    let mass_after_redo_table = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((mass_after_redo_table.volume_mm3 - vol_5_mm3).abs() < 1e-2);

    // Save, close, and reopen; verify 5-deg and 0-deg solids persist.
    let path = document_fixture_path!("/memory/model-state-taper-4127.opd");
    Client::new(owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document,
            new_full_document_name: path.into(),
        })
        .unwrap();
    Client::new(owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: document,
            force: true,
        })
        .unwrap();
    Client::new(owner.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.into(),
            ..Default::default()
        })
        .unwrap();
    let reopened_copy = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((reopened_copy.volume_mm3 - vol_5_mm3).abs() < 1e-2);
    Client::new(owner.document_host())
        .model_states()
        .activate(&RepRef { id: primary_id })
        .unwrap();
    let reopened_primary = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((reopened_primary.volume_mm3 - vol_0_mm3).abs() < 1e-4);
}
