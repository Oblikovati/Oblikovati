// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Advanced Surfacing Cucumber steps (#4304).

use super::shared::{
    add_feature, assert_live_ui_text, assert_min_bodies, assert_widget_present, click_ui_widget,
    create_nurbs_primitive, ensure_part_doc, list_model_features, start_named_tool,
};
use super::{
    audit::{collections::add_flat_patch, drawn_panels::click_panel},
    captured_panel::assert_captured,
    menu_ws2::{
        file_io::{IMPORTED, move_bodies_to_file},
        image_viewer,
    },
    nav_pick::view_pick::assert_reported,
    subd_mesh_ext::{cage_faces, mesh_ops_a, mesh_ops_c, mesh_repair, subd_ops_c},
    surfaces_ext::{faces::add_box, shells},
    transform::transform_cv::assert_transform_panel,
};
use crate::{
    steps::{expect, shell::live_controls::nodes},
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_api::{
    types::{Point, SHADED_WITH_EDGES_RENDERING, Vector},
    wire::{FeatureRefArgs, SetCameraArgs, SetDisplayModeArgs},
};
use serde_json::json;

#[given("a part document is open")]
#[given("an empty part is open")]
#[given("an empty part")]
#[given("a running session")]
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
    // Only a NURBS surface has hulls; the plane of the primitives is a subdivision body.
    add_flat_patch(world, "Patch1", [0.0, 10.0], [0.0, 10.0]);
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
    // The primitive plane is a subdivision body, which has no CVs of a surface.
    add_flat_patch(world, "Srf1", [-5.0, 5.0], [-5.0, 5.0]);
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
    super::nav_pick::view_pick::pick_all(world, &["TemplatedSrf1"]);
    start_named_tool(world, "Template");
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
    add_box(world, "BoxInFile", [[0.0; 3], [4.0, 3.0, 2.0]]);
    move_bodies_to_file(world, IMPORTED);
    create_nurbs_primitive(world, "plane", "SceneObj1");
}

#[given(regex = r#"^objects "([^"]+)" and "([^"]+)"$"#)]
fn given_two_named_objects(world: &mut BddWorld, first: String, second: String) {
    create_nurbs_primitive(world, "plane", &first);
    create_nurbs_primitive(world, "plane", &second);
}

#[when(regex = r"^I click (Build|Go)$")]
fn when_click_action_button(world: &mut BddWorld, label: String) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_shown = nodes.iter().any(|node| node.name == label);
    // A property panel accepts its values with OK; it has no Build button.
    click_ui_widget(world, if is_shown { &label } else { "OK" });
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

#[when("I show it")]
fn when_show_it(world: &mut BddWorld) {
    if let Some(file) = image_viewer::waiting_image(world) {
        return image_viewer::show_image(world, &file);
    }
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

/// Open the part of the ribbon that has the icon `tool`. It can be on the Surface tab or on the
/// View tab, and a narrow window shows its group as one button.
///
/// # Example
/// `show_tool_icon(world, "Pick Visible");`
pub(crate) fn show_tool_icon(world: &mut BddWorld, tool: &str) {
    let is_shown = |world: &BddWorld| nodes(world).iter().any(|node| node.name == tool);
    let openers = [
        ("Surface", "tab"),
        ("Curves", "button"),
        ("Evaluate", "button"),
        ("Modify", "button"),
        ("Sculpt & Refine", "button"),
        ("Mesh", "button"),
        ("View", "tab"),
        ("More Visibility commands", "button"),
        ("More Navigate commands", "button"),
    ];
    for (opener, role) in openers {
        if is_shown(world) {
            return;
        }
        let opened = world.click_widget_with_role(opener, role);
        opened.unwrap_or_else(|e| panic!("open {opener:?} for the icon {tool:?}: {e}"));
    }
}

/// The ribbon design gives some tools a short label.
fn icon_label(tool: &str) -> &str {
    match tool {
        "Reverse Curve" => "Reverse",
        _ => tool,
    }
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut BddWorld, tool: String) {
    ensure_part_doc(world);
    let icon = icon_label(tool.trim());
    show_tool_icon(world, icon);
    world
        .double_click_widget(icon)
        .unwrap_or_else(|e| panic!("double-click tool icon {tool:?}: {e}"));
}

#[when(
    regex = r"^I start (File(?: .+)?|Surface(?:s)?(?: .+?)?|Curve(?:s)?(?: .+?)?|CV(?: .+?)?|Edit(?: .+?)?|SubD(?: .+?)?|Subdiv(?: .+?)?|Mesh(?: .+?)?|Freeform(?: .+?)?|Align(?: .+?)?|Array(?: .+?)?|Attach(?: .+?)?|Bend(?: .+?)?|Bevel(?: .+?)?|Birail(?: .+?)?|Blend(?: .+?)?|Bridge(?: .+?)?|Canvas(?: .+?)?|Center(?: .+?)?|Check Model|Cone(?: .+?)?|Construction(?: .+?)?|Corner(?: .+?)?|Cube(?: .+?)?|Curvature(?: .+?)?|Cylinder(?: .+?)?|Deform(?: .+?)?|Detach(?: .+?)?|Diagnostic(?: .+?)?|Display(?: .+?)?|Draft(?: .+?)?|Duplicate(?: .+?)?|Extend(?: .+?)?|Extrude(?: .+?)?|Fair(?: .+?)?|Fillet(?: .+?)?|Fit(?: .+?)?|Flange(?: .+?)?|Intersect(?: .+?)?|Keypoint(?: .+?)?|Lattice(?: .+?)?|Layer(?: .+?)?|Local(?: .+?)?|Locator(?:s)?(?: .+?)?|Measure(?: .+?)?|Mirror(?: .+?)?|Move(?: .+?)?|Multi-Surface(?: .+?)?|Network(?: .+?)?|New (?:CV|Edit Point|Sketch) Curve|Non-Proportional(?: .+?)?|Object(?: .+?)?|Offset(?: .+?)?|Paint(?: .+?)?|Patch(?: .+?)?|Path(?: .+?)?|Pick(?: [^,]+?)?|Pivot(?: .+?)?|Planar(?: .+?)?|Planarize(?: .+?)?|Plane(?: .+?)?|Preferences(?: .+?)?|Primitive(?:s)?(?: .+?)?|Project(?: .+?)?|Proportional(?: .+?)?|Rail(?: .+?)?|Rebuild(?: .+?)?|Render(?: .+?)?|Reverse(?: .+?)?|Revolve(?: .+?)?|Rotate(?: .+?)?|Round(?: .+?)?|Ruled(?: .+?)?|Scale(?: .+?)?|Set (?:Planar|Local Axes|Pivot)(?: .+?)?|Shell(?: .+?)?|Skin(?: .+?)?|Smooth(?: .+?)?|Sphere(?: .+?)?|Square(?: .+?)?|Stitch(?: .+?)?|Stretch(?: .+?)?|Sweep(?: .+?)?|Symmetry(?: .+?)?|Symmetric Modeling|Taper(?: .+?)?|Torus(?: .+?)?|Transform(?: .+?)?|Transformer Rig|Trim(?: .+?)?|Tube(?: .+?)?|Twist(?: .+?)?|Untrim(?: .+?)?|Unwrap(?: .+?)?|Utilities(?: .+?)?|View(?: .+?)?|Visual Clip|Windows(?: .+?)?|Yaw/Pitch|Zebra(?: .+?)?|Zoom|Accelerated Surface|Add Points|Angular Deviation|Animation Sweep|Arc|Azimuth/Elevation|Break & Join|Calibrate 1:1|Circle|Circular Arc|Close|Closest Point|Cloud to Mesh|Combine (?:Curves|Surfaces)|Conform Rig|Constraint (?:Continuity|Curvature Type|Direction Type|Interpolation)|Contact Analysis|Contour|Convert to NURBS|Crease Subdiv Edge|Displacement Map to Mesh|Dynamo(?: Player)?|Ellipse|Feature Modifier|Gap Check|Geometry Mapping|Grid Preset|Horizon|Line Tangent|Line-arc|Lines|Look At|Markup|Mass Properties|Min/Max Curvature|Modify Subdiv Crease|NURBS to (?:Bézier|Mesh)|Pedestrian Protection|Place Tool|Profile Sweep|Rotational Scale|Soft Proportional Modification)(?: from the (?:Surface )?ribbon)?$"
)]
fn when_start_tool(world: &mut BddWorld, tool: String) {
    ensure_part_doc(world);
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

#[then("it shows these controls with these defaults:")]
#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_shows_controls_with_defaults(world: &mut BddWorld, step: &Step) {
    let text = step.docstring.as_deref();
    let text = text.expect("the captured controls below the step");
    if !assert_transform_panel(world, text) {
        assert_captured(world, text);
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_starts_directly(world: &mut BddWorld) {
    // A search for the name "Options" also finds a button of the window (#4405).
    expect::dialog_open(world, false);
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
    // A setting can have a comma in its name, thus only the quotation marks divide the list.
    let names: Vec<&str> = settings.split('"').skip(1).step_by(2).collect();
    assert!(!names.is_empty(), "{settings:?}: expected names in quotes");
    crate::steps::expect::text_in_panel(world, &names);
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut BddWorld, expected: String) {
    assert_live_ui_text(world, &expected);
}
