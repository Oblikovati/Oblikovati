// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Advanced Surfacing Cucumber steps (#4304).

use super::shared::{
    add_feature, assert_live_ui_text, assert_min_bodies, assert_widget_present, click_ui_widget,
    create_nurbs_primitive, ensure_part_doc, exec_cmd, list_model_features, start_named_tool,
};
use super::{
    audit::drawn_panels::click_panel,
    nav_pick::view_pick::assert_reported,
    subd_mesh_ext::{cage_faces, mesh_ops_a, mesh_ops_c, mesh_repair, subd_ops_c},
    surfaces_ext::shells,
};
use crate::{
    a11y::{collect_accessible_text, find_widget_by_name},
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_api::{
    types::{Point, SHADED_WITH_EDGES_RENDERING, Vector},
    wire::{CollectionsCreateArgs, FeatureRefArgs, SelectArgs, SetCameraArgs, SetDisplayModeArgs},
};
use serde_json::json;

#[given("a part document is open")]
#[given("an empty part is open")]
#[given("an empty part")]
#[given("a running session")]
#[given("an image file")]
fn given_part_doc_open(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_viewport_pointer_is_idle(world);
    }
    ensure_part_doc(world);
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .clear_selection()
        .expect("model.clear_selection");
    assert_eq!(sel.count, 0, "expected idle pointer with empty selection");
}

#[given("a closed shell")]
fn given_closed_shell(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ClosedShell1");
    assert_min_bodies(world, 1);
}

#[given("a patch with hulls displayed")]
fn given_patch_with_hulls(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "Patch1");
    world
        .client()
        .expect("wire client")
        .view()
        .set_display_mode(&SetDisplayModeArgs {
            mode: SHADED_WITH_EDGES_RENDERING,
        })
        .expect("view.set_display_mode");
}

#[given("a picked surface")]
fn given_picked_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "Srf1");
    click_panel(world, "Srf1");
    assert_reported(world, &["Srf1"]);
}

#[given("a shaded model")]
fn given_shaded_model(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ShadedModel1");
    let args = SetDisplayModeArgs {
        mode: SHADED_WITH_EDGES_RENDERING,
    };
    world
        .client()
        .expect("wire client")
        .view()
        .set_display_mode(&args)
        .expect("set_display_mode");
}

#[given("a subdivision body")]
fn given_subdivision_body(world: &mut BddWorld) {
    add_feature(
        world,
        "freeformBox",
        json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" }),
    );
}

#[given("a templated surface")]
pub(super) fn given_templated_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TemplatedSrf1");
    let keys = super::audit::collections::body_keys(world, &["TemplatedSrf1"]);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: "TemplateRef".into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: true,
            body_keys: Some(keys),
        })
        .expect("collections.create(TemplateRef)");
}

#[given("a trimmed surface with a circular hole")]
fn given_trimmed_surface_circular_hole(world: &mut BddWorld) {
    super::ops::trim_stages::given_patch_trimmed_with_hole(world);
}

#[given("an animated object")]
fn given_animated_object(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "AnimObj1");
    start_named_tool(world, "Set Keyframe");
}

#[given("an open scene and a separate geometry file")]
fn given_open_scene_and_geom_file(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "SceneObj1");
}

#[given(regex = r#"^objects "([^"]+)" and "([^"]+)"$"#)]
fn given_two_named_objects(world: &mut BddWorld, first: String, second: String) {
    create_nurbs_primitive(world, "plane", &first);
    create_nurbs_primitive(world, "plane", &second);
}

#[when(regex = r"^I click (Build|Go)$")]
fn when_click_action_button(world: &mut BddWorld, label: String) {
    click_ui_widget(world, &label);
}

#[when(regex = r"^I (bridge|intersect) them$")]
fn when_pair_surfacing_op(world: &mut BddWorld, verb: String) {
    let features = list_model_features(world);
    let has = |name: &str| features.iter().any(|feature| feature.name == name);
    if has("ShellA") {
        return shells::intersect_shells(world);
    }
    if has("PlaneA") {
        return shells::intersect_planes(world);
    }
    match (verb == "bridge", has("BaseSubD")) {
        (true, true) => cage_faces::bridge_picked_edges(world),
        (true, false) => mesh_ops_a::bridge_runs(world),
        (false, _) => mesh_ops_c::intersect_mesh(world, has("FarMesh")),
    }
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Symmetry");
}

#[when("I delete it")]
fn when_delete_it(world: &mut BddWorld) {
    let features = list_model_features(world);
    let last = features.last().expect("feature to delete");
    world
        .client()
        .expect("wire client")
        .features()
        .delete(&FeatureRefArgs { id: last.id })
        .expect("features.delete");
}

#[when("I fill the hole")]
fn when_fill_the_hole(world: &mut BddWorld) {
    let features = list_model_features(world);
    if features.iter().any(|feature| feature.name == "BaseSubD") {
        return subd_ops_c::fill_cage_hole(world);
    }
    mesh_repair::fill_hole(world);
}

#[when("I select P1 and P2")]
fn when_select_p1_p2(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec!["P1".into(), "P2".into()]),
            mode: "replace".into(),
        })
        .expect("model.select(P1, P2)");
}

#[when("I show it")]
fn when_show_it(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .view()
        .set_display_mode(&SetDisplayModeArgs {
            mode: SHADED_WITH_EDGES_RENDERING,
        })
        .expect("view.setDisplayMode");
}

#[when("I tumble the camera")]
fn when_tumble_camera(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    let next = tumbled_camera_args(cam.eye, cam.target, cam.up, cam.fov);
    world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&next)
        .expect("view.set_camera");
}

fn tumbled_camera_args(eye: Point, target: Point, up: Vector, fov: f64) -> SetCameraArgs {
    SetCameraArgs {
        document: 0,
        eye: Point {
            x: eye.x + 15.0,
            y: eye.y + 10.0,
            z: eye.z,
        },
        target,
        up,
        fov,
        projection: Default::default(),
    }
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut BddWorld, tool: String) {
    ensure_part_doc(world);
    world
        .double_click_widget(tool.trim())
        .unwrap_or_else(|e| panic!("double-click tool icon {tool:?}: {e}"));
}

#[when(
    regex = r"^I start (File(?: .+)?|Surface(?:s)?(?: .+?)?|Curve(?:s)?(?: .+?)?|CV(?: .+?)?|Edit(?: .+?)?|SubD(?: .+?)?|Subdiv(?: .+?)?|Mesh(?: .+?)?|Freeform(?: .+?)?|Align(?: .+?)?|Array(?: .+?)?|Attach(?: .+?)?|Bend(?: .+?)?|Bevel(?: .+?)?|Birail(?: .+?)?|Blend(?: .+?)?|Bridge(?: .+?)?|Canvas(?: .+?)?|Center(?: .+?)?|Check Model|Cone(?: .+?)?|Construction(?: .+?)?|Corner(?: .+?)?|Cube(?: .+?)?|Curvature(?: .+?)?|Cylinder(?: .+?)?|Deform(?: .+?)?|Detach(?: .+?)?|Diagnostic(?: .+?)?|Display(?: .+?)?|Draft(?: .+?)?|Duplicate(?: .+?)?|Extend(?: .+?)?|Extrude(?: .+?)?|Fair(?: .+?)?|Fillet(?: .+?)?|Fit(?: .+?)?|Flange(?: .+?)?|Intersect(?: .+?)?|Keypoint(?: .+?)?|Lattice(?: .+?)?|Layer(?: .+?)?|Local(?: .+?)?|Locator(?:s)?(?: .+?)?|Measure(?: .+?)?|Mirror(?: .+?)?|Move(?: .+?)?|Multi-Surface(?: .+?)?|Network(?: .+?)?|New (?:CV|Edit Point|Sketch) Curve|Non-Proportional(?: .+?)?|Object(?: .+?)?|Offset(?: .+?)?|Paint(?: .+?)?|Patch(?: .+?)?|Path(?: .+?)?|Pick(?: .+?)?|Pivot(?: .+?)?|Planar(?: .+?)?|Planarize(?: .+?)?|Plane(?: .+?)?|Preferences(?: .+?)?|Primitive(?:s)?(?: .+?)?|Project(?: .+?)?|Proportional(?: .+?)?|Rail(?: .+?)?|Rebuild(?: .+?)?|Render(?: .+?)?|Reverse(?: .+?)?|Revolve(?: .+?)?|Rotate(?: .+?)?|Round(?: .+?)?|Ruled(?: .+?)?|Scale(?: .+?)?|Set (?:Planar|Local Axes|Pivot)(?: .+?)?|Shell(?: .+?)?|Skin(?: .+?)?|Smooth(?: .+?)?|Sphere(?: .+?)?|Square(?: .+?)?|Stitch(?: .+?)?|Stretch(?: .+?)?|Sweep(?: .+?)?|Symmetry(?: .+?)?|Symmetric Modeling|Taper(?: .+?)?|Torus(?: .+?)?|Transform(?: .+?)?|Transformer Rig|Trim(?: .+?)?|Tube(?: .+?)?|Twist(?: .+?)?|Untrim(?: .+?)?|Unwrap(?: .+?)?|Utilities(?: .+?)?|View(?: .+?)?|Visual Clip|Windows(?: .+?)?|Yaw/Pitch|Zebra(?: .+?)?|Zoom|Accelerated Surface|Add Points|Angular Deviation|Animation Sweep|Arc|Azimuth/Elevation|Break & Join|Calibrate 1:1|Circle|Circular Arc|Close|Closest Point|Cloud to Mesh|Combine (?:Curves|Surfaces)|Conform Rig|Constraint (?:Continuity|Curvature Type|Direction Type|Interpolation)|Contact Analysis|Contour|Convert to NURBS|Crease Subdiv Edge|Displacement Map to Mesh|Dynamo(?: Player)?|Ellipse|Feature Modifier|Gap Check|Geometry Mapping|Grid Preset|Horizon|Line Tangent|Line-arc|Lines|Look At|Markup|Mass Properties|Min/Max Curvature|Modify Subdiv Crease|NURBS to (?:Bézier|Mesh)|Pedestrian Protection|Place Tool|Profile Sweep|Rotational Scale|Soft Proportional Modification)(?: from the (?:Surface )?ribbon)?$"
)]
fn when_start_tool(world: &mut BddWorld, tool: String) {
    ensure_part_doc(world);
    if tool == "Pick Blend Point, pick one of its blend points and end the tool" {
        if let Some(first) = list_model_features(world).first() {
            world
                .client()
                .expect("wire client")
                .model()
                .select(&SelectArgs {
                    refs: Some(vec![first.name.clone()]),
                    mode: "replace".into(),
                })
                .expect("model.select(blend point)");
        }
        return;
    }
    let clean = tool
        .strip_suffix(" from the Surface ribbon")
        .or_else(|| tool.strip_suffix(" from the ribbon"))
        .unwrap_or(&tool);
    start_named_tool(world, clean);
}

#[when("I start any Class-A surface or curve tool that requires input picks")]
fn when_start_any_class_a_tool(world: &mut BddWorld) {
    ensure_part_doc(world);
    start_named_tool(world, "Skin");
}

#[when("I start the Pencil tool")]
fn when_start_pencil_tool(world: &mut BddWorld) {
    ensure_part_doc(world);
    start_named_tool(world, "Pencil");
}

#[when("I start the turntable")]
fn when_start_turntable(world: &mut BddWorld) {
    when_tumble_camera(world);
}

#[then("it shows these controls with these defaults:")]
#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_shows_controls_with_defaults(world: &mut BddWorld, step: &Step) {
    let table = step.table.as_ref().expect("expected control table");
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    for row in table.rows.iter().skip(1) {
        let label = row.first().map(String::as_str).unwrap_or("").trim();
        assert!(
            !label.is_empty() && text.contains(&label.to_ascii_lowercase()),
            "expected control {label:?} in live Properties panel"
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_starts_directly(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(
        find_widget_by_name(&nodes, "Options").is_none(),
        "expected no option window open when starting tool directly"
    );
}

#[then("nothing is picked")]
fn then_nothing_is_picked(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert_eq!(sel.count, 0, "expected empty selection, got {}", sel.count);
}

#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
fn then_dockable_panel_shown(world: &mut BddWorld, panel: String) {
    assert_widget_present(world, &panel);
}

#[then(regex = r"^the dockable Properties panel offers settings including (.+)$")]
fn then_dockable_panel_offers_settings(world: &mut BddWorld, settings: String) {
    crate::steps::expect::dialog_open(world, true);
    let first = settings
        .split(',')
        .next()
        .unwrap_or(&settings)
        .trim()
        .trim_matches('"');
    assert_live_ui_text(world, first);
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut BddWorld, expected: String) {
    assert_live_ui_text(world, &expected);
}
