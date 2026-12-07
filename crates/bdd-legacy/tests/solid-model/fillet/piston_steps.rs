// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Fillet piston requirements (fillet-15..19, #4228).

use super::super::super::*;
use super::piston_setup::{
    add_rounded_pocket_cut, add_short_edge_tangent_pocket, click_edge_near, extrude_rect_block,
};
use super::setup::{
    FILLET_WINDOW, accept_fillet_and_wait, click_any_solid_edge, click_fillet_control,
    open_fillet_fixture, open_fillet_ribbon, replace_fillet_field,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    wire::{AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs, featureargs::Extrude},
};
use oblikovati_model::feature::part::PartFeatureDefinition;
use std::cell::RefCell;

thread_local! {
    static SELECTED_CUT_EDGE: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

#[given("a solid with a rounded pocket whose rim consists of eight tangent-continuous edges")]
fn solid_with_8_edge_rounded_pocket(world: &mut ApplicationWorld) {
    open_fillet_fixture(world, "fixtures/cad/blank-metric-part.opd");
    extrude_rect_block(world, -50.0, -40.0, 50.0, 40.0, "30 mm");
    add_rounded_pocket_cut(world);
}

#[when("the user opens Fillet and selects one rim edge with tangent propagation on")]
fn open_fillet_and_select_rim_edge(world: &mut ApplicationWorld) {
    open_fillet_ribbon(world);
    assert!(
        world.checked("Tangent Propagation"),
        "expected Tangent Propagation on by default"
    );
    click_edge_near(world, [0.0, -1.5, 3.0]);
}

#[then("all eight tangent-continuous edges are highlighted as the selection set")]
#[then("the tangent-continuous chain is selected again")]
fn eight_tangent_edges_selected(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().selected_edge_count,
        8,
        "expected 8 tangent-continuous edges selected"
    );
    let text = super::super::super::world::squeezed(&world.window_text(FILLET_WINDOW));
    assert!(
        text.contains("8Edges"),
        "expected 8 Edges in Fillet panel, saw {text}"
    );
}

#[then("a 3 mm constant radius accepted once rounds all eight edges")]
fn accept_3mm_rounds_all_eight_edges(world: &mut ApplicationWorld) {
    replace_fillet_field(world, "Radius", "3 mm");
    accept_fillet_and_wait(world);
    let browser = world.state().browser.expect("expected browser");
    let fillet = browser
        .features
        .iter()
        .find(|f| f.name == "Fillet1")
        .expect("expected Fillet1 in browser");
    let seed = browser
        .fillet_edits
        .get(&fillet.id)
        .expect("expected Fillet1 edit seed");
    assert_eq!(seed.edge_count, 8, "expected 8 filleted edges in Fillet1");
}

#[given("Fillet is open with one edge selected and tangent propagation on")]
fn fillet_open_with_one_edge_and_tangent_on(world: &mut ApplicationWorld) {
    solid_with_8_edge_rounded_pocket(world);
    open_fillet_and_select_rim_edge(world);
    eight_tangent_edges_selected(world);
}

#[when("the user turns tangent propagation off")]
fn turn_tangent_propagation_off(world: &mut ApplicationWorld) {
    click_fillet_control(world, "TangentPropagation");
    assert!(!world.checked("Tangent Propagation"));
}

#[then("only the selected edge remains in the selection set")]
fn only_selected_edge_remains(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().selected_edge_count,
        1,
        "expected only 1 selected edge when tangent propagation is off"
    );
    let text = super::super::super::world::squeezed(&world.window_text(FILLET_WINDOW));
    assert!(
        text.contains("1Edge"),
        "expected 1 Edge in Fillet panel, saw {text}"
    );
}

#[when("the user turns tangent propagation on again")]
fn turn_tangent_propagation_on_again(world: &mut ApplicationWorld) {
    click_fillet_control(world, "TangentPropagation");
    assert!(world.checked("Tangent Propagation"));
}

#[given("a part with twelve features whose third feature is a cut")]
fn part_with_twelve_features_third_is_cut(world: &mut ApplicationWorld) {
    open_fillet_fixture(world, "fixtures/cad/blank-metric-part.opd");
    extrude_rect_block(world, 0.0, 0.0, 80.0, 60.0, "30 mm");
    let client = Client::new(world.app().owner.document_host());
    let sk2 = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .unwrap();
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk2.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![65.0, 45.0]), Some(vec![75.0, 55.0])]),
            ..Default::default()
        })
        .unwrap();
    client
        .features()
        .add_feature(&Extrude {
            sketch_index: sk2.sketch_index,
            distance: "35 mm".into(),
            operation: "join".into(),
            ..Default::default()
        })
        .unwrap();
    let sk3 = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .unwrap();
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk3.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![55.0, -5.0]), Some(vec![85.0, 25.0])]),
            ..Default::default()
        })
        .unwrap();
    client
        .features()
        .add_feature(&Extrude {
            sketch_index: sk3.sketch_index,
            distance: "30 mm".into(),
            operation: "cut".into(),
            ..Default::default()
        })
        .unwrap();
    for i in 1..=9 {
        client
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec![oblikovati_api::types::WORK_REF_XY_PLANE.into()]),
                offset: format!("-{} mm", i * 5),
                ..Default::default()
            })
            .unwrap();
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(
        browser.features.len(),
        12,
        "expected 12 features before fillet"
    );
}

#[when("the user selects an edge produced by that cut and applies a 3 mm constant fillet")]
fn select_cut_edge_and_apply_3mm_fillet(world: &mut ApplicationWorld) {
    open_fillet_ribbon(world);
    click_edge_near(world, [5.5, 2.5, 1.5]);
    let selected = world
        .state()
        .fillet_selection
        .expect("expected selected cut edge")
        .1;
    assert_eq!(selected.len(), 1, "expected 1 cut edge selected");
    SELECTED_CUT_EDGE.with(|cell| *cell.borrow_mut() = Some(selected[0].clone()));
    replace_fillet_field(world, "Radius", "3 mm");
    accept_fillet_and_wait(world);
}

#[then("the fillet is accepted and every feature reports healthy")]
fn fillet_accepted_and_every_feature_healthy(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(
        browser.features.len(),
        13,
        "expected 13 features after Fillet1"
    );
    assert!(browser.features.iter().any(|f| f.name == "Fillet1"));
    for f in &browser.features {
        assert!(!f.suppressed, "feature {} should not be suppressed", f.name);
    }
    let doc = world.active_id();
    let eval = world.app().owner.part_scenes_current(doc).unwrap();
    for rec in eval.health() {
        assert!(
            matches!(
                rec.status,
                oblikovati_model::feature::FeatureEvaluationStatus::Healthy
            ),
            "feature {:?} not healthy: {:?}",
            rec.feature,
            rec.status
        );
    }
}

#[then("the filleted edge is the one that was selected")]
fn filleted_edge_matches_selected(world: &mut ApplicationWorld) {
    let want = SELECTED_CUT_EDGE
        .with(|cell| cell.borrow().clone())
        .expect("expected recorded cut edge key");
    let doc = world.active_id();
    let app = world.app();
    let session = app.owner.documents().workspace().session(doc).unwrap();
    let fillet_def = session
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find_map(|f| match f.definition() {
            PartFeatureDefinition::Fillet(def) => Some(def),
            _ => None,
        })
        .expect("expected Fillet feature in history");
    assert_eq!(
        fillet_def.edges(),
        &[want],
        "expected Fillet1 to reference the exact selected cut edge"
    );
}

#[given("Fillet is open with one edge selected")]
fn fillet_open_with_one_edge_selected(world: &mut ApplicationWorld) {
    open_fillet_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    open_fillet_ribbon(world);
    click_any_solid_edge(world, false);
}

#[when("the user enters a radius of 0.5 mm")]
fn enter_half_mm_radius(world: &mut ApplicationWorld) {
    replace_fillet_field(world, "Radius", "0.5 mm");
}

#[then("the preview shows the blend and accepting creates it")]
fn preview_shows_blend_and_accepting_creates_it(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active 0.5 mm fillet preview"
    );
    assert!(world.run_is_enabled("OK"), "expected OK enabled for 0.5 mm");
    accept_fillet_and_wait(world);
    let browser = world.state().browser.expect("expected browser");
    assert!(browser.features.iter().any(|f| f.name == "Fillet1"));
}

#[given("a solid with two sets of edges")]
fn solid_with_two_sets_of_edges(world: &mut ApplicationWorld) {
    open_fillet_fixture(world, "fixtures/cad/blank-metric-part.opd");
    extrude_rect_block(world, 0.0, 0.0, 60.0, 60.0, "40 mm");
}

#[when(
    "the user applies 10 mm to the first set and continues the command with 2 mm on the second set"
)]
fn apply_10mm_and_continue_with_2mm(world: &mut ApplicationWorld) {
    open_fillet_ribbon(world);
    click_edge_near(world, [3.0, 0.0, 4.0]);
    assert_eq!(
        world.state().selected_edge_count,
        1,
        "expected first edge selected for 10 mm fillet"
    );
    replace_fillet_field(world, "Radius", "10 mm");
    click_fillet_control(world, "+");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(FILLET_WINDOW).is_some(),
        "expected Fillet panel to stay open after Apply & Create New (+)"
    );
    assert_eq!(
        world.state().selected_edge_count,
        0,
        "expected edge selection cleared after Apply & Create New"
    );
    click_any_solid_edge(world, false);
    replace_fillet_field(world, "Radius", "2 mm");
    accept_fillet_and_wait(world);
}

#[then("both fillets exist as separate history entries with their radii")]
fn both_fillets_exist_with_radii(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let f1 = browser
        .features
        .iter()
        .find(|f| f.name == "Fillet1")
        .expect("expected Fillet1 in browser");
    let f2 = browser
        .features
        .iter()
        .find(|f| f.name == "Fillet2")
        .expect("expected Fillet2 in browser");
    let r1 = browser
        .fillet_edits
        .get(&f1.id)
        .expect("expected Fillet1 edit seed")
        .radius
        .replace(' ', "");
    let r2 = browser
        .fillet_edits
        .get(&f2.id)
        .expect("expected Fillet2 edit seed")
        .radius
        .replace(' ', "");
    assert!(
        r1 == "10mm" || r1 == "1cm" || r1 == "10.0mm",
        "expected Fillet1 radius 10 mm, got {r1}"
    );
    assert!(
        r2 == "2mm" || r2 == "0.2cm" || r2 == "2.0mm",
        "expected Fillet2 radius 2 mm, got {r2}"
    );
}

#[given(
    "a solid with a rounded pocket whose rim has a 3 mm straight edge tangent to two 15 mm arcs"
)]
fn solid_with_short_edge_tangent_pocket(world: &mut ApplicationWorld) {
    open_fillet_fixture(world, "fixtures/cad/blank-metric-part.opd");
    extrude_rect_block(world, -35.0, -30.0, 35.0, 30.0, "30 mm");
    add_short_edge_tangent_pocket(world);
}

#[when("the user opens Fillet and selects the 3 mm short edge with tangent propagation on")]
fn open_fillet_and_select_short_edge(world: &mut ApplicationWorld) {
    open_fillet_ribbon(world);
    assert!(
        world.checked("Tangent Propagation"),
        "expected Tangent Propagation on by default"
    );
    click_edge_near(world, [0.0, -1.5, 3.0]);
}

#[then("all four tangent-continuous edges are highlighted as the selection set")]
fn four_tangent_edges_selected(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().selected_edge_count,
        4,
        "expected 4 tangent-continuous edges selected"
    );
    let text = super::super::super::world::squeezed(&world.window_text(FILLET_WINDOW));
    assert!(
        text.contains("4Edges"),
        "expected 4 Edges in Fillet panel, saw {text}"
    );
}

#[then("a 10 mm constant radius accepted once rounds the entire tangent chain")]
fn accept_10mm_rounds_entire_tangent_chain(world: &mut ApplicationWorld) {
    replace_fillet_field(world, "Radius", "10 mm");
    accept_fillet_and_wait(world);
    let browser = world.state().browser.expect("expected browser");
    let fillet = browser
        .features
        .iter()
        .find(|f| f.name == "Fillet1")
        .expect("expected Fillet1 in browser");
    let seed = browser
        .fillet_edits
        .get(&fillet.id)
        .expect("expected Fillet1 edit seed");
    assert_eq!(seed.edge_count, 4, "expected 4 filleted edges in Fillet1");
    let r = seed.radius.replace(' ', "");
    assert!(
        r == "10mm" || r == "1cm" || r == "10.0mm",
        "expected Fillet1 radius 10 mm, got {r}"
    );
}
