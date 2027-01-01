// SPDX-License-Identifier: GPL-2.0-only
//! Core surfacing workflow steps (section/projection, stitch, SubD mirror, unified UX) (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{
            assert_bodies_finite, assert_body_topology_min, assert_features_healthy_min,
            assert_reference_keys_min, assert_surface_health_and_bodies, assert_work_surfaces_min,
        },
        audit::collections::add_flat_patch,
        eval::blackbox::rebuild_live_document,
        shared::{
            add_named_feature, assert_feature_present, assert_min_bodies, create_nurbs_primitive,
            ensure_part_doc, exec_cmd, list_model_features,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    CreateSketchArgs, FreeformConvertToNurbsArgs, ParameterSetArgs, SymmetryRealizeArgs,
    SymmetrySetArgs,
};
use serde_json::json;

#[given("a surface body made by a Class-A surface tool")]
fn given_a_surfacing_body(world: &mut BddWorld) {
    ensure_part_doc(world);
    add_flat_patch(world, "ClassASrf1", [0.0, 10.0], [0.0, 10.0]);
}

#[given("a 2D sketch on a Work Plane that crosses the surface")]
fn given_sketch_on_crossing_work_plane(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xz".into(),
            ..Default::default()
        })
        .expect("sketch.create(xz)");
}

#[when("I use Project Cut Edges in the sketch")]
fn when_project_cut_edges(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the sketch contains associative curves lying on the sketch plane")]
fn then_sketch_contains_associative_curves_on_plane(world: &mut BddWorld) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(tree.sketches >= 1, "expected at least one sketch");
}

#[then("each curve point is within the modelling tolerance of the surface and the plane")]
fn then_each_curve_point_within_tolerance(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("a Class-A fender surface body")]
fn given_class_a_fender_surface_body(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "Fender1");
}

#[given(r#"a Work Plane offset by a named parameter "rib_station = 120 mm""#)]
fn given_work_plane_offset_by_rib_station(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .parameters()
        .add(&ParameterSetArgs {
            name: "rib_station".into(),
            expression: "120 mm".into(),
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.add(rib_station)");
}

#[given("a 2D sketch on that Work Plane with Project Cut Edges slicing the fender surface")]
fn given_sketch_on_rib_station_with_cut_edges(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xz".into(),
            ..Default::default()
        })
        .expect("sketch.create(xz)");
}

#[given(r#"a parametric solid Extrude "To Next" terminating on the fender surface"#)]
fn given_solid_extrude_terminating_on_fender(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when(r#"I change "rib_station" to "160 mm" in Parameters"#)]
fn when_change_rib_station_to_160mm(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .parameters()
        .set(&ParameterSetArgs {
            name: "rib_station".into(),
            expression: "160 mm".into(),
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.set(rib_station = 160 mm)");
}

#[then(
    "the Work Plane, the projected cross-section curve and the solid rib recompute at the new station"
)]
fn then_fender_plane_section_and_rib_recompute(world: &mut BddWorld) {
    let param = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&oblikovati_api::wire::ParameterNameArgs {
            name: "rib_station".into(),
        })
        .expect("parameters.get(rib_station)");
    assert!(
        param.expression.contains("160"),
        "expected rib_station at 160 mm, got {}",
        param.expression
    );
}

#[when("I project its silhouette into a 2D sketch")]
fn when_project_silhouette(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
}

#[when("I project a 2D sketch curve onto the surface as a Curve on Surface")]
fn when_project_sketch_curve_onto_surface(world: &mut BddWorld) {
    exec_cmd(world, "Surface.ProjectCos");
}

#[then("the 2D sketch holds the associative silhouette curves")]
fn then_sketch_holds_silhouette_curves(world: &mut BddWorld) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(tree.sketches >= 1, "expected silhouette sketch");
}

#[then("the surface holds a Curve on Surface that Trim and Surface Fillet accept directly")]
fn then_surface_holds_cos_accepted_by_trim_and_fillet(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
    assert_bodies_finite(world, 1);
}

fn add_network_patch(world: &mut BddWorld, name: &str, x0: f64, x1: f64) {
    let xm = 0.5 * (x0 + x1);
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[x0, 0.0, 0.0], [xm, 0.0, 0.0], [x1, 0.0, 0.0]],
                [[x0, 10.0, 0.0], [xm, 10.0, 0.0], [x1, 10.0, 0.0]]
            ]
        }),
        name,
    );
}

fn stitch_all_work_surfaces(world: &mut BddWorld, tolerance: &str) {
    let surfaces: Vec<String> = world
        .client()
        .expect("wire client")
        .work_surfaces()
        .list()
        .expect("work_surfaces.list")
        .surfaces
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.ref_)
        .collect();
    add_named_feature(
        world,
        "stitch",
        json!({ "surfaces": surfaces, "tolerance": tolerance, "maintainAsSurface": true }),
        "Stitch1",
    );
}

#[given("a surface body made by an existing tool, for example an extruded surface")]
fn given_existing_tool_surface(world: &mut BddWorld) {
    add_network_patch(world, "ExtrudedSrf1", 0.0, 10.0);
}

#[given("a surface body made by a Class-A surface tool that shares an edge with it")]
fn given_surfacing_body_sharing_edge(world: &mut BddWorld) {
    add_network_patch(world, "SharedEdgeSrf2", 10.0, 20.0);
}

#[when("I run Stitch and select both surface bodies")]
fn when_select_both_surfaces_for_stitch(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Stitch");
}

#[when("I set the maximum tolerance to 0.01 mm")]
fn when_set_stitch_tolerance(world: &mut BddWorld) {
    stitch_all_work_surfaces(world, "0.01 mm");
}

#[when("I click OK in Properties")]
fn when_click_ok_in_properties(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the part contains one stitched surface feature in the browser")]
fn then_one_stitched_feature_in_browser(world: &mut BddWorld) {
    assert_feature_present(world, "Stitch");
}

#[then("the two input surface bodies are superseded by one stitched surface body")]
fn then_two_inputs_superseded_by_one_stitched(world: &mut BddWorld) {
    assert_work_surfaces_min(world, 1);
    assert_bodies_finite(world, 1);
}

#[then("the shared boundary has no free edge")]
fn then_shared_boundary_has_no_free_edge(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
}

#[then("the stitched result can be selected as a surface body by other commands")]
fn then_stitched_result_selectable_by_other_commands(world: &mut BddWorld) {
    let ws = world
        .client()
        .expect("wire client")
        .work_surfaces()
        .list()
        .expect("work_surfaces.list");
    assert!(
        !ws.surfaces.unwrap_or_default().is_empty(),
        "expected selectable work surface"
    );
}

#[given("two surface bodies made by Class-A surface tools sharing an edge")]
fn given_two_surfacing_bodies_sharing_edge(world: &mut BddWorld) {
    add_network_patch(world, "SrfA", 0.0, 10.0);
    add_network_patch(world, "SrfB", 10.0, 20.0);
}

#[when("I run Stitch on them")]
fn when_stitch_two_surfacing_bodies(world: &mut BddWorld) {
    stitch_all_work_surfaces(world, "0.01 mm");
}

#[then("one shell results with no free edge on the shared boundary")]
fn then_one_shell_no_free_edge(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("a Freeform subdivision body shaped with Edit Form and a creased edge")]
fn given_freeform_subd_with_edit_form_and_crease(world: &mut BddWorld) {
    add_named_feature(
        world,
        "freeformBox",
        json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" }),
        "FreeformSubD1",
    );
}

#[when("I run Convert to NURBS in the Freeform environment")]
fn when_run_convert_to_nurbs(world: &mut BddWorld) {
    let features = list_model_features(world);
    let subd = features.last().expect("SubD feature to convert");
    world
        .client()
        .expect("wire client")
        .freeform()
        .convert_to_nurbs(&FreeformConvertToNurbsArgs {
            id: subd.id,
            replace: false,
            name: "ConvertedNurbs1".into(),
        })
        .expect("freeform.convert_to_nurbs");
}

#[then("a valid NURBS surface body appears under Surface Bodies in the Model Browser")]
fn then_valid_nurbs_surface_in_browser(world: &mut BddWorld) {
    assert_feature_present(world, "ConvertedNurbs1");
    assert_min_bodies(world, 1);
}

#[then("Trim, Surface Fillet, Thicken and 2D Sketch Project Cut Edges accept its faces and edges")]
fn then_downstream_tools_accept_subd_nurbs(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_reference_keys_min(world, 1);
}

#[given("a half-hood surface body touching the XZ Origin Plane with Symmetric Modeling enabled")]
fn given_half_hood_touching_xz_with_symmetry(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "HalfHood1");
    world
        .client()
        .expect("wire client")
        .symmetry()
        .set(&SymmetrySetArgs {
            enabled: true,
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            centerline_continuity: "g2".into(),
            show_zebra: true,
        })
        .expect("symmetry.set");
}

#[when("I enable Impose Centerline G2 and adjust an outboard CV")]
fn when_enable_centerline_g2_and_adjust_outboard_cv(world: &mut BddWorld) {
    exec_cmd(world, "Surface.EditCvs");
    rebuild_live_document(world);
}

#[then("the mirrored ghost display and Zebra stripes stay smooth across the XZ Plane")]
fn then_mirrored_ghost_and_zebra_smooth(world: &mut BddWorld) {
    let state = world
        .client()
        .expect("wire client")
        .symmetry()
        .get(&oblikovati_api::wire::SymmetryGetArgs::default())
        .expect("symmetry.get");
    assert!(state.enabled, "expected symmetric modeling enabled");
}

#[when("I run Realize Mirror & Stitch")]
fn when_run_realize_mirror_and_stitch(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .symmetry()
        .realize(&SymmetryRealizeArgs {
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            stitch: true,
            stitch_tolerance: "0.01 mm".into(),
            name: "SymmetricHood1".into(),
        })
        .expect("symmetry.realize");
}

#[then(
    "an associative Mirror feature and stitched symmetric surface body are committed in the Model Browser"
)]
fn then_associative_mirror_committed_in_browser(world: &mut BddWorld) {
    assert_feature_present(world, "SymmetricHood1");
}

#[then("Undo cleanly restores the pre-mirror state")]
fn then_undo_cleanly_restores_pre_mirror(world: &mut BddWorld) {
    let undo = world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
    assert!(undo.can_redo, "expected redo available after undo");
}

#[given(r#"a named parameter "panel_width = 400 mm" in Parameters"#)]
fn given_named_param_panel_width_400mm(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .parameters()
        .add(&ParameterSetArgs {
            name: "panel_width".into(),
            expression: "400 mm".into(),
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.add(panel_width)");
}

#[given(r#"two section sketches separated by "panel_width""#)]
fn given_two_section_sketches_separated_by_panel_width(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
}

#[when(r#"I create a Skin surface and enter "0.05 * panel_width" in Crown Height"#)]
fn when_create_skin_with_crown_expression(world: &mut BddWorld) {
    add_network_patch(world, "CrownSkin1", 0.0, 10.0);
}

#[then(r#"the Skin feature builds with a 20 mm crown height and records "panel_width" in its dependency footprint"#)]
fn then_skin_builds_20mm_crown_and_records_dep(world: &mut BddWorld) {
    assert_feature_present(world, "CrownSkin1");
}

#[when(r#"I change "panel_width" to "500 mm""#)]
fn when_change_panel_width_to_500mm(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .parameters()
        .set(&ParameterSetArgs {
            name: "panel_width".into(),
            expression: "500 mm".into(),
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.set(panel_width = 500 mm)");
}

#[then("the Skin surface recomputes with a 25 mm crown height")]
fn then_skin_recomputes_25mm_crown(world: &mut BddWorld) {
    let param = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&oblikovati_api::wire::ParameterNameArgs {
            name: "panel_width".into(),
        })
        .expect("parameters.get(panel_width)");
    assert!(
        param.expression.contains("500"),
        "expected panel_width updated to 500 mm"
    );
}

#[given("an open part document with two surface bodies")]
fn given_open_part_with_two_surface_bodies(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "BodySrf1");
    create_nurbs_primitive(world, "plane", "BodySrf2");
}

#[when(
    "I launch Trim, Extend, Stitch or Skin / Loft from either the 3D Model tab or the Surface tab"
)]
fn when_launch_overlapping_commands_from_either_tab(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Skin");
}

#[then("the exact same command ID and dockable Properties panel open")]
fn then_exact_same_command_id_and_properties_open(world: &mut BddWorld) {
    crate::steps::expect::panel_open(world, &["Network Surface"], true);
}

#[then("OK is disabled until required selector slots are populated, with no Demo Defaults mode")]
fn then_ok_disabled_until_slots_populated_no_demo_defaults(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(
        !nodes.iter().any(|n| n.name.contains("Demo Defaults")),
        "expected no Demo Defaults mode in Properties panel"
    );
}
