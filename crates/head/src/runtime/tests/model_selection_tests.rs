// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on Model Browser rows and on the model select items (#4308).
use super::super::DesktopRuntime;
use super::{author_extruded_part, call_wire};
use oblikovati_api::wire::{
    METHOD_COLOR_SCHEMES_SET_ACTIVE, METHOD_VIEW_SET_CAMERA, METHOD_WORK_PLANES_CREATE,
};
use oblikovati_command_core::{OriginItem, PanelValue};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};
use oblikovati_gui::{GuiBrowserChoice, GuiCommandState, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

pub(super) type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The camera looks down on the box from above; the center of the window shows its top face.
pub(super) fn runtime_over_box() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Rows", "5 mm");
    let camera =
        json!({"eye": [1.0, 0.5, 12.0], "target": [1.0, 0.5, 0.0], "up": [0, 1, 0], "fov": 0.4});
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, camera);
    frame(&mut rt);
    rt
}

fn frame(rt: &mut Runtime) {
    rt.step_frame([1280, 800], [1.0; 2], 0.016).expect("frame");
}

fn document(rt: &Runtime) -> u64 {
    rt.workspace.active_document_id().expect("a document").raw()
}

fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = document(rt);
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

pub(super) fn choose_feature(rt: &mut Runtime, feature: u64) {
    let feature = DatumFeatureId(feature);
    let document = document(rt);
    rt.handle_shell_action(&GuiShellAction::SelectBrowserFeature { document, feature });
}

fn sketch(rt: &mut Runtime) -> DocumentSketchId {
    shown(rt).browser.expect("browser").sketches[0].id
}

fn choose_sketch(rt: &mut Runtime, toggle: bool) {
    let sketch = sketch(rt);
    let action = GuiShellAction::SelectBrowserSketch {
        document: document(rt),
        sketch,
        toggle,
    };
    rt.handle_shell_action(&action);
}

pub(super) fn click_model(rt: &mut Runtime, pixel: [i32; 2], toggle: bool) {
    let action = GuiShellAction::ClickModel {
        document: document(rt),
        pixel,
        toggle,
        extrude_profile: None,
    };
    rt.handle_shell_action(&action);
}

fn field(rt: &Runtime, id: &str) -> Option<PanelValue> {
    let tool = rt.workspace.repl().active_tool().expect("an open tool");
    tool.commit_values().get(id).cloned()
}

fn picked(item: &str) -> Option<PanelValue> {
    Some(PanelValue::Selection(vec![item.into()]))
}

fn shown(rt: &mut Runtime) -> GuiCommandState {
    frame(rt);
    rt.build_frame_commands()
}

fn solid(rt: &mut Runtime) -> u64 {
    let browser = shown(rt).browser.expect("browser");
    browser.features.first().expect("the extrusion").id.0
}

#[test]
fn a_feature_row_stays_selected_until_escape_and_has_an_outline() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let extrusion = solid(&mut rt);
    choose_feature(&mut rt, extrusion);
    assert_eq!(rt.status_message, "1 item selected");
    let browser = shown(&mut rt).browser.unwrap();
    assert_eq!(browser.selected_feature, Some(DatumFeatureId(extrusion)));
    let outline = rt.take_work_overlay().expect("outline").lines;
    assert_eq!(outline.len(), 12, "a box has 12 edges");
    rt.escape_active_interaction();
    assert_eq!(rt.status_message, "Ready");
    let browser = shown(&mut rt).browser.unwrap();
    assert!(browser.selected_features.is_empty());
    assert!(rt.take_work_overlay().expect("no outline").lines.is_empty());
}

/// The four lines of a selected plane alone looked like a sketch rectangle (#4404).
#[test]
fn a_selected_origin_plane_is_a_filled_surface_and_an_axis_is_a_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    choose(&mut rt, GuiBrowserChoice::Origin(OriginItem::YzPlane));
    frame(&mut rt);
    let shown = rt.take_work_overlay().expect("the plane");
    assert_eq!((shown.planes.len(), shown.lines.len()), (1, 4), "{shown:?}");
    assert!(shown.planes[0].fill.a > 0.1 && shown.planes[0].fill.a < 0.9);
    choose(&mut rt, GuiBrowserChoice::Origin(OriginItem::YAxis));
    frame(&mut rt);
    let shown = rt.take_work_overlay().expect("the axis");
    assert_eq!((shown.planes.len(), shown.lines.len()), (0, 1), "{shown:?}");
}

/// An add-in read an empty selection while the window showed "1 item selected" (#4429).
#[test]
fn the_selection_of_the_window_is_the_selection_of_an_add_in() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let extrusion = solid(&mut rt);
    choose_feature(&mut rt, extrusion);
    assert_eq!(wire_selection(&mut rt), [format!("feature:{extrusion}")]);
    rt.escape_active_interaction();
    assert!(wire_selection(&mut rt).is_empty());
}

fn wire_selection(rt: &mut Runtime) -> Vec<String> {
    let mut no_picture = || Err("no picture in this test".into());
    let reply = rt.dispatch_wire("model.selection", b"{}", &mut no_picture);
    let reply: serde_json::Value = serde_json::from_slice(&reply.expect("reply")).expect("json");
    let refs = reply["refs"].as_array().cloned().unwrap_or_default();
    refs.iter()
        .map(|it| it.as_str().expect("text").into())
        .collect()
}

#[test]
fn control_click_selects_more_rows_and_a_body_row_marks_its_body() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let extrusion = solid(&mut rt);
    choose_sketch(&mut rt, false);
    let more = GuiBrowserChoice::ToggleFeatureSelection(DatumFeatureId(extrusion));
    choose(&mut rt, more.clone());
    let sketch = sketch(&mut rt);
    let browser = shown(&mut rt).browser.unwrap();
    assert_eq!(browser.selected_sketches, [sketch]);
    assert_eq!(browser.selected_features, [DatumFeatureId(extrusion)]);
    choose(&mut rt, more);
    assert!(shown(&mut rt).browser.unwrap().selected_features.is_empty());
    let key = shown(&mut rt).browser.unwrap().bodies[0].key.clone();
    let body = GuiBrowserChoice::Body {
        key: key.clone(),
        feature: DatumFeatureId(extrusion),
        toggle: false,
    };
    choose(&mut rt, body);
    assert_eq!(shown(&mut rt).selected_body_keys, [key]);
}

#[test]
fn a_click_on_the_model_selects_a_face_and_an_empty_place_clears() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_model(&mut rt, [640, 400], false);
    assert!(rt.selected_model_items()[0].starts_with("face:"));
    assert!(shown(&mut rt).model_face_chosen);
    click_model(&mut rt, [1200, 780], true);
    assert_eq!(
        rt.selected_model_items().len(),
        1,
        "Ctrl keeps the selection"
    );
    click_model(&mut rt, [1200, 780], false);
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn a_new_sketch_starts_on_the_selected_plane_and_on_no_other_item() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "5 mm"});
    let plane = call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane)["ref"].clone();
    let plane = plane.as_str().unwrap().trim_start_matches("plane/");
    let plane = plane.parse().unwrap();
    let extrusion = solid(&mut rt);
    choose_feature(&mut rt, extrusion);
    rt.handle_shell_action(&GuiShellAction::ChooseSketchPlane);
    assert_eq!(rt.active_sketch(), None, "the window asks for a plane");
    choose_feature(&mut rt, plane);
    rt.handle_shell_action(&GuiShellAction::ChooseSketchPlane);
    assert!(rt.active_sketch().is_some(), "{}", rt.status_message);
    assert!(rt.selected_model_items().is_empty());
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    choose(&mut rt, GuiBrowserChoice::Origin(OriginItem::YzPlane));
    rt.handle_shell_action(&GuiShellAction::ChooseSketchPlane);
    assert_eq!(rt.status_message, "Started sketch on YZ");
}

#[test]
fn a_panel_takes_an_origin_row_and_a_work_plane_row_and_refuses_a_wrong_row() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "5 mm"});
    let plane = call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane)["ref"].clone();
    let plane = plane
        .as_str()
        .unwrap()
        .trim_start_matches("plane/")
        .parse()
        .unwrap();
    rt.start_command("Pattern.Mirror").unwrap();
    let extrusion = solid(&mut rt);
    choose_feature(&mut rt, extrusion);
    let source = format!("feature:{extrusion}");
    assert_eq!(
        field(&rt, "sources"),
        picked(&source),
        "{}",
        rt.status_message
    );
    choose_feature(&mut rt, extrusion + 40);
    choose_sketch(&mut rt, false);
    assert!(
        rt.status_message.contains("work plane"),
        "{}",
        rt.status_message
    );
    choose(&mut rt, GuiBrowserChoice::Origin(OriginItem::YzPlane));
    assert_eq!(field(&rt, "mirror_plane"), picked("origin/plane/yz"));
    choose_feature(&mut rt, plane);
    assert_eq!(
        field(&rt, "mirror_plane"),
        picked(&format!("plane/{plane}"))
    );
    assert!(
        rt.selected_model_items().is_empty(),
        "the panel has the items"
    );
}

#[test]
fn a_sketch_row_gives_its_only_profile_to_an_extrusion() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Create.Extrude").unwrap();
    choose_sketch(&mut rt, false);
    let profile = format!("sketch:{}/profile/0", sketch(&mut rt).0);
    assert_eq!(
        field(&rt, "profiles"),
        picked(&profile),
        "{}",
        rt.status_message
    );
}

#[test]
fn a_command_starts_with_the_items_that_were_selected_before() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    choose_sketch(&mut rt, false);
    click_model(&mut rt, [640, 400], true);
    let face = rt.selected_model_items()[1].clone();
    rt.start_command("Modify.Shell").unwrap();
    assert_eq!(
        field(&rt, "remove_faces"),
        picked(&face),
        "a shell takes no sketch"
    );
    assert!(
        rt.status_message
            .starts_with("Selected items in the panel: 1."),
        "{}",
        rt.status_message
    );
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn a_sketch_that_opens_is_no_longer_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    choose_sketch(&mut rt, false);
    assert_eq!(rt.selected_model_items().len(), 1);
    let (document, sketch) = (document(&rt), sketch(&mut rt));
    rt.edit_sketch(document, sketch).expect("open the sketch");
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn the_toolbar_is_at_the_selected_items_and_beside_a_clicked_face() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert_eq!(shown(&mut rt).selection_corner, None);
    let extrusion = solid(&mut rt);
    choose_feature(&mut rt, extrusion);
    let corner = shown(&mut rt).selection_corner.expect("corner");
    // The camera looks at the middle of the box, thus its corner is up and to the left.
    assert!(corner[0] < 640 && corner[1] < 400, "{corner:?}");
    click_model(&mut rt, [660, 390], false);
    let [x, y] = shown(&mut rt).face_toolbar_anchor.expect("anchor");
    assert!((x - 660).abs() <= 1 && (y - 390).abs() <= 1, "{x} {y}");
    rt.start_command("Create.Extrude").expect("extrude");
    let busy = shown(&mut rt);
    assert!(busy.selection_corner.is_none() && busy.face_toolbar_anchor.is_none());
}

#[test]
fn the_color_scheme_gives_the_color_of_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let extrusion = solid(&mut rt);
    choose_feature(&mut rt, extrusion);
    frame(&mut rt);
    let first = rt.take_work_overlay().expect("outline").lines;
    let scheme = json!({"name": "Sky"});
    call_wire(&mut rt, METHOD_COLOR_SCHEMES_SET_ACTIVE, scheme);
    let second = rt.take_work_overlay().expect("new color").lines;
    assert_ne!(first[0].color, second[0].color);
}

#[test]
fn cancel_ends_the_tool_at_once_when_an_item_is_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let extrusion = solid(&mut rt);
    choose_feature(&mut rt, extrusion);
    rt.handle_shell_action(&GuiShellAction::OpenFeatureEdit(DatumFeatureId(extrusion)));
    frame(&mut rt);
    assert!(rt.shell.property_panel().is_open());
    rt.escape_active_interaction();
    frame(&mut rt);
    assert!(!rt.shell.property_panel().is_open());
    assert!(rt.workspace.repl().active_tool().is_none());
    rt.escape_active_interaction();
    assert!(rt.selected_model_items().is_empty());
}

/// The status bar told that an occurrence of a pattern "is not shown" while its panel was open.
#[test]
fn an_occurrence_of_a_pattern_has_no_outline_of_its_own() {
    use super::super::work_overlay::has_outline;
    assert!(!has_outline("occurrence:0,1"));
    assert!(has_outline("face:0:1"));
}

/// The root row had a mark in the browser, but nothing in the view showed the selection (#4429).
#[test]
fn the_root_row_outlines_the_bodies_of_the_part() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.select_whole_document();
    frame(&mut rt);
    let outline = rt.take_work_overlay().expect("outline").lines;
    assert_eq!(outline.len(), 12, "a box has 12 edges");
    assert!(shown(&mut rt).browser.unwrap().root_selected);
    rt.escape_active_interaction();
    frame(&mut rt);
    assert!(rt.take_work_overlay().expect("no outline").lines.is_empty());
}

/// `model.select` changed only the answer of `model.selection`; the view and the browser showed
/// nothing (#4429).
#[test]
fn the_window_shows_the_selection_of_an_add_in() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let extrusion = solid(&mut rt);
    let row = format!("feature:{extrusion}");
    call_wire(&mut rt, "model.select", json!({"refs": [row, "no-item"]}));
    frame(&mut rt);
    assert_eq!(rt.selected_model_items(), [row]);
    let browser = shown(&mut rt).browser.unwrap();
    assert_eq!(browser.selected_features, [DatumFeatureId(extrusion)]);
    assert_eq!(
        wire_selection(&mut rt).len(),
        2,
        "the add-in keeps its own list"
    );
    click_model(&mut rt, [640, 400], false);
    frame(&mut rt);
    assert!(rt.selected_model_items()[0].starts_with("face:"));
    call_wire(&mut rt, "model.clearSelection", json!({}));
    frame(&mut rt);
    assert!(rt.selected_model_items().is_empty());
}

/// A click on a wire outlined its edge, but no row of the browser was marked (#4429).
#[test]
fn a_click_on_a_wire_marks_its_body_and_a_click_on_the_box_does_not() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let points = json!([[0.0, 0.5, 2.0], [2.0, 0.5, 2.0]]);
    let args = json!({"shape": "line", "points": points});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, "features.add", line);
    frame(&mut rt);
    click_model(&mut rt, [640, 400], false);
    assert!(rt.selected_model_items()[0].starts_with("edge:"));
    let state = shown(&mut rt);
    let wire = &state.browser.expect("browser").curve_bodies[0];
    assert_eq!(
        state.selected_body_keys.as_slice(),
        std::slice::from_ref(&wire.key)
    );
    click_model(&mut rt, [640, 380], false);
    assert!(rt.selected_model_items()[0].starts_with("face:"));
    assert!(shown(&mut rt).selected_body_keys.is_empty());
}
