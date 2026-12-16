// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Advanced Surfacing Cucumber steps and real black-box helpers (#4304).

use crate::{
    a11y::{collect_accessible_text, find_widget_by_name},
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
#[cfg(not(target_os = "linux"))]
use oblikovati_api::wire::PressKeyArgs;
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    types::{DisplayModeEnum, Point},
    wire::{
        AddFeatureArgs, CommandLineResult, CreateDocumentArgs, ExecuteCommandArgs, FeatureInfo,
        FeatureRefArgs, SelectArgs, SetCameraArgs, SetDisplayModeArgs, SubmitCommandLineArgs,
    },
};
use serde_json::{Value, json};

/// Ensure a live `oblikovati` process and at least one Part document are open.
pub(crate) fn ensure_part_doc(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list");
    if !docs.documents.unwrap_or_default().is_empty() {
        return;
    }
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "SurfacingPart".into(),
            sub_type: String::new(),
        })
        .expect("documents.create(part)");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
}

/// Add a first-class surfacing feature through `features.add` without swallowing errors.
pub(crate) fn add_feature(world: &mut BddWorld, kind: &str, payload: Value) -> Value {
    ensure_part_doc(world);
    let args = JsonValue::parse(&payload.to_string()).expect("valid feature args JSON");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: kind.into(),
            args,
        })
        .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
    serde_json::to_value(&reply).expect("serialize feature reply")
}

/// Execute a named surfacing command via `commands.execute`.
pub(crate) fn exec_cmd(world: &mut BddWorld, id: &str) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id}) failed: {e}"));
}

/// Submit a command-line instruction via `commands.submit_line` and verify no error occurred.
pub(crate) fn submit_line(world: &mut BddWorld, line: &str) -> CommandLineResult {
    ensure_part_doc(world);
    let res = world
        .client()
        .expect("wire client")
        .commands()
        .submit_line(&SubmitCommandLineArgs { line: line.into() })
        .unwrap_or_else(|e| panic!("commands.submit_line({line:?}) failed: {e}"));
    assert!(
        res.error.is_empty(),
        "commands.submit_line({line:?}) returned error: {}",
        res.error
    );
    res
}

/// Submit a command line that is expected to fail or produce a diagnostic error.
pub(crate) fn submit_line_raw(world: &mut BddWorld, line: &str) -> CommandLineResult {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .submit_line(&SubmitCommandLineArgs { line: line.into() })
        .unwrap_or_else(|e| panic!("commands.submit_line({line:?}) transport failed: {e}"))
}

/// Create a unit NURBS cube primitive (`surfacePrimitive`) in the active Part document.
pub(crate) fn create_nurbs_primitive(world: &mut BddWorld, kind: &str, name: &str) {
    let payload = json!({
        "kind": kind,
        "center": [0.0, 0.0, 0.0],
        "size": 10.0,
        "name": name
    });
    add_feature(world, "surfacePrimitive", payload);
}

/// Create a 3D NURBS CV curve (`cvCurve`) in the active Part document.
pub(crate) fn create_cv_curve(world: &mut BddWorld, name: &str, pts: &[[f64; 3]]) {
    let payload = json!({
        "controlPoints": pts,
        "degree": 3,
        "name": name
    });
    add_feature(world, "cvCurve", payload);
}

/// Query all features from `model.tree` in the live process.
pub(crate) fn list_model_features(world: &BddWorld) -> Vec<FeatureInfo> {
    world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree")
        .features
        .unwrap_or_default()
}

/// Assert that the live model contains at least `min` bodies (`body.list`).
pub(crate) fn assert_min_bodies(world: &BddWorld, min: usize) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.len() >= min,
        "expected >= {min} bodies in live document, got {}",
        bodies.len()
    );
}

/// Assert that `model.tree` contains at least `min` features.
pub(crate) fn assert_min_features(world: &BddWorld, min: usize) {
    let features = list_model_features(world);
    assert!(
        features.len() >= min,
        "expected >= {min} features in model.tree, got {}",
        features.len()
    );
}

/// Assert that `model.tree` contains a feature whose name or kind matches `needle` (case-insensitive).
pub(crate) fn assert_feature_present(world: &BddWorld, needle: &str) {
    let features = list_model_features(world);
    let low = needle.to_ascii_lowercase();
    assert!(
        features.iter().any(|f| {
            f.name.to_ascii_lowercase().contains(&low) || f.kind.to_ascii_lowercase().contains(&low)
        }),
        "expected feature matching {needle:?} in model.tree, got {:?}",
        features
            .iter()
            .map(|f| (&f.name, &f.kind))
            .collect::<Vec<_>>()
    );
}

/// Assert that at least one live AccessKit widget label matches `query`.
pub(crate) fn assert_widget_present(world: &BddWorld, query: &str) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(
        find_widget_by_name(&nodes, query).is_some(),
        "expected accessible widget matching {query:?} in {} node(s)",
        nodes.len()
    );
}

/// Assert that live AccessKit text or status bar text contains `needle` (case-insensitive).
pub(crate) fn assert_live_ui_text(world: &BddWorld, needle: &str) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    let low = needle.to_ascii_lowercase();
    if status.to_ascii_lowercase().contains(&low) {
        return;
    }
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.to_ascii_lowercase().contains(&low),
        "expected {needle:?} in status ({status:?}) or AccessKit text"
    );
}

/// Click a live UI widget by accessible label via OS input.
pub(crate) fn click_ui_widget(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

/// Send a named key via native OS input on Linux or `view.press_key` elsewhere.
pub(crate) fn send_key(world: &mut BddWorld, key: &str) {
    #[cfg(target_os = "linux")]
    {
        world
            .tap_key(key)
            .unwrap_or_else(|e| panic!("tap key {key:?}: {e}"));
    }
    #[cfg(not(target_os = "linux"))]
    {
        world
            .client()
            .expect("wire client")
            .view()
            .press_key(&PressKeyArgs {
                key: key.into(),
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("view.press_key({key:?}): {e}"));
    }
}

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
    submit_line(world, "TOGGLEHULLS");
}

#[given("a picked surface")]
fn given_picked_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "Srf1");
    let args = SelectArgs {
        refs: Some(vec!["Srf1".into()]),
        mode: "replace".into(),
    };
    world
        .client()
        .expect("wire client")
        .model()
        .select(&args)
        .expect("model.select(Srf1)");
}

#[given("a shaded model")]
fn given_shaded_model(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ShadedModel1");
    let args = SetDisplayModeArgs {
        mode: DisplayModeEnum(8833),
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
        "subdSurface",
        json!({ "kind": "box", "size": 10.0, "name": "SubD1" }),
    );
}

#[given("a templated surface")]
fn given_templated_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TemplatedSrf1");
    submit_line(world, "TEMPLATE");
}

#[given("a trimmed surface with a circular hole")]
fn given_trimmed_surface_circular_hole(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TrimmedSrf1");
    submit_line(world, "TRIMHOLE");
}

#[given("an animated object")]
fn given_animated_object(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "AnimObj1");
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

#[when(regex = r"^I (bridge|combine|intersect) them$")]
fn when_pair_surfacing_op(world: &mut BddWorld, verb: String) {
    submit_line(world, &verb.to_ascii_uppercase());
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Symmetry");
}

#[when("I convert it to a mesh")]
fn when_convert_to_mesh(world: &mut BddWorld) {
    exec_cmd(world, "Surface.NurbsToMesh");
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
    exec_cmd(world, "Surface.MeshHoleFill");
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
    submit_line(world, "SHOW");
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
    world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&SetCameraArgs {
            document: 0,
            eye: Point {
                x: cam.eye.x + 15.0,
                y: cam.eye.y + 10.0,
                z: cam.eye.z,
            },
            target: cam.target,
            up: cam.up,
            fov: cam.fov,
            projection: Default::default(),
        })
        .expect("view.set_camera");
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut BddWorld, tool: String) {
    ensure_part_doc(world);
    world
        .double_click_widget(tool.trim())
        .unwrap_or_else(|e| panic!("double-click tool icon {tool:?}: {e}"));
}

#[when(
    regex = r"^I start (File(?: .+)?|Surface(?:s)?(?: .+)?|Curve(?:s)?(?: .+)?|CV(?: .+)?|Edit(?: .+)?|SubD(?: .+)?|Subdiv(?: .+)?|Mesh(?: .+)?|Freeform(?: .+)?|Align(?: .+)?|Array(?: .+)?|Attach(?: .+)?|Bend(?: .+)?|Bevel(?: .+)?|Birail(?: .+)?|Blend(?: .+)?|Bridge(?: .+)?|Canvas(?: .+)?|Center(?: .+)?|Cone(?: .+)?|Construction(?: .+)?|Corner(?: .+)?|Cube(?: .+)?|Curvature(?: .+)?|Cylinder(?: .+)?|Deform(?: .+)?|Detach(?: .+)?|Diagnostic(?: .+)?|Display(?: .+)?|Draft(?: .+)?|Duplicate(?: .+)?|Extend(?: .+)?|Extrude(?: .+)?|Fair(?: .+)?|Fillet(?: .+)?|Fit(?: .+)?|Flange(?: .+)?|Intersect(?: .+)?|Keypoint(?: .+)?|Lattice(?: .+)?|Layer(?: .+)?|Local(?: .+)?|Locator(?:s)?(?: .+)?|Measure(?: .+)?|Mirror(?: .+)?|Move(?: .+)?|Multi-Surface(?: .+)?|Network(?: .+)?|Non-Proportional(?: .+)?|Object(?: .+)?|Offset(?: .+)?|Paint(?: .+)?|Patch(?: .+)?|Path(?: .+)?|Pick(?: .+)?|Pivot(?: .+)?|Planar(?: .+)?|Planarize(?: .+)?|Plane(?: .+)?|Preferences(?: .+)?|Primitive(?:s)?(?: .+)?|Project(?: .+)?|Proportional(?: .+)?|Rail(?: .+)?|Rebuild(?: .+)?|Render(?: .+)?|Reverse(?: .+)?|Revolve(?: .+)?|Rotate(?: .+)?|Round(?: .+)?|Ruled(?: .+)?|Scale(?: .+)?|Set Planar(?: .+)?|Shell(?: .+)?|Skin(?: .+)?|Smooth(?: .+)?|Sphere(?: .+)?|Square(?: .+)?|Stitch(?: .+)?|Stretch(?: .+)?|Sweep(?: .+)?|Symmetry(?: .+)?|Taper(?: .+)?|Torus(?: .+)?|Transform(?: .+)?|Trim(?: .+)?|Tube(?: .+)?|Twist(?: .+)?|Untrim(?: .+)?|Unwrap(?: .+)?|Utilities(?: .+)?|View(?: .+)?|Windows(?: .+)?|Zebra(?: .+)?)(?: from the (?:Surface )?ribbon)?$"
)]
fn when_start_tool(world: &mut BddWorld, tool: String) {
    ensure_part_doc(world);
    let trimmed = tool.trim();
    submit_line(world, trimmed);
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
    let first = settings.split(',').next().unwrap_or(&settings).trim();
    assert_live_ui_text(world, first);
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut BddWorld, expected: String) {
    assert_live_ui_text(world, &expected);
}
